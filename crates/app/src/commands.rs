//! Execução dos comandos da fase 1 (ENGINE_VISION2 §5): `run`, `screenshot`,
//! `check`. Silêncio no sucesso (R13); erro = tabela TOON com
//! `code/file/line/msg/fix`. A composição concreta fica aqui no `app`.

use std::path::{Path, PathBuf};

use api::{EngineError, Formatter};
use cli::{Cli, Command, formatter, report_error};
use events::EventBus;

use crate::Project;

/// Executa o comando parseado; devolve o exit code (0 ok, 1 erro, 2 uso).
pub fn execute(cli: Cli, root: PathBuf) -> i32 {
    let fmt = formatter(&cli.format);
    if cli.frame_list.is_some() && !matches!(cli.command, Command::Filmstrip) {
        return report_error(
            &EngineError::new(
                "E110",
                "--frames com lista só é válido com filmstrip",
                "use --frames N para run/screenshot ou engine filmstrip --frames 0,10",
            ),
            fmt.as_ref(),
        );
    }
    if cli.frame.is_some() && !matches!(cli.command, Command::Ascii) {
        return report_error(
            &EngineError::new(
                "E110",
                "--frame só é válido com ascii",
                "use engine ascii --frame N ou --frames N",
            ),
            fmt.as_ref(),
        );
    }
    if cli.overlay
        && !matches!(
            cli.command,
            Command::Run | Command::Screenshot | Command::Filmstrip | Command::Ascii
        )
    {
        return report_error(
            &EngineError::new(
                "E110",
                "--overlay só é válido com run, screenshot, filmstrip ou ascii",
                "use engine screenshot --overlay ou remova --overlay",
            ),
            fmt.as_ref(),
        );
    }
    if !cli.expect.is_empty() && !matches!(cli.command, Command::Test | Command::Cycle) {
        return report_error(
            &EngineError::new(
                "E122",
                "--expect só é válido com test ou cycle",
                "use engine test --expect \"player.pos.x==5 @frame 120\"",
            ),
            fmt.as_ref(),
        );
    }
    if matches!(cli.command, Command::New) {
        return match crate::newcmd::run(&root, cli.name.as_deref().unwrap_or("")) {
            Ok(code) => code,
            Err(e) => report_error(&e, fmt.as_ref()),
        };
    }
    if cli.window {
        return match window_mode(cli, &root) {
            Ok(code) => code,
            Err(e) => report_error(&e, fmt.as_ref()),
        };
    }
    match run(cli, &root, fmt.as_ref()) {
        Ok(code) => code,
        Err(e) => report_error(&e, fmt.as_ref()),
    }
}

/// Modo janela (feature `desktop`); sem a feature o build headless responde
/// com correção, nunca abre nada em silêncio (R18).
fn window_mode(cli: Cli, root: &Path) -> Result<i32, EngineError> {
    if !matches!(cli.command, Command::Run) {
        return Err(EngineError::new(
            "E105",
            "--window só é válido com run",
            "use engine run --window (a janela roda até fechar)",
        ));
    }
    if cli.log {
        return Err(EngineError::new(
            "E107",
            "log em modo janela ainda não é suportado",
            "rode engine run --log no modo headless ou remova --log",
        ));
    }
    #[cfg(feature = "desktop")]
    {
        let mut project = Project::build(root, cli.seed)?;
        if cli.record {
            project.start_recording(&cli.out)?;
        }
        if cli.overlay {
            project.set_overlay(cli.select);
        }
        let options = window::WindowOptions {
            vsync: cli.vsync,
            stats: cli.stats,
            max_frames: cli.frames_set.then_some(cli.frames),
            ..window::WindowOptions::default()
        };
        window::desktop::run_with(Box::new(project), "Genflust", options)?;
        Ok(0)
    }
    #[cfg(not(feature = "desktop"))]
    {
        let _ = (cli, root);
        Err(EngineError::new(
            "E105",
            "engine compilado sem backend de janela",
            "rode cargo run -p app --features desktop -- run --window",
        ))
    }
}

fn run(cli: Cli, root: &Path, fmt: &dyn Formatter) -> Result<i32, EngineError> {
    if cli.record && !matches!(cli.command, Command::Run) {
        return Err(EngineError::new(
            "E108",
            "--record só é válido com run",
            "use engine run --record (headless ou com --window)",
        ));
    }
    match cli.command {
        Command::Check => crate::check::run(root, fmt),
        Command::Test => crate::testcmd::run(
            root,
            fmt,
            &cli.expect,
            if cli.frames_set {
                cli.frames
            } else if cli.expect.is_empty() {
                30
            } else {
                1
            },
            &cli.out,
        ),
        Command::Cycle => Ok(crate::cycle::run(
            root,
            fmt,
            &cli.expect,
            if cli.frames_set { cli.frames } else { 60 },
        )),
        Command::Snapshot => crate::snapshotcmd::run(
            root,
            fmt,
            cli.snapshot_action.as_deref(),
            cli.snapshot_path.as_deref(),
            cli.frames,
            cli.frames_set,
        ),
        Command::Api => crate::api_cmd::run(
            root,
            fmt,
            cli.emit.as_deref(),
            cli.out_set.then_some(cli.out.as_path()),
        ),
        Command::Eval => crate::evalcmd::run(
            root,
            fmt,
            cli.eval_code.as_deref(),
            cli.seed,
            cli.frames,
            cli.frames_set,
        ),
        Command::Dev => crate::devcmd::run(
            root,
            fmt,
            cli.seed,
            cli.frames_set.then_some(cli.frames),
            cli.timeout_ms,
            cli.overlay,
            cli.select,
        ),
        Command::Rewind => crate::rewindcmd::run(
            root,
            fmt,
            cli.rewind_back.unwrap_or(0),
            cli.seed,
            cli.frames,
            cli.frames_set,
            cli.out_set.then_some(cli.out.as_path()),
        ),
        Command::Playtest => crate::playtest::run(
            root,
            fmt,
            cli.seed,
            if cli.frames_set { cli.frames } else { 300 },
            cli.timeout_ms,
        ),
        Command::Why => {
            crate::why::run(root, fmt, &cli.query, cli.seed, cli.frames, cli.frames_set)
        }
        Command::Plugin => crate::plugincmd::run(
            root,
            fmt,
            cli.plugin_action.as_deref(),
            cli.plugin_name.as_deref(),
        ),
        Command::New => unreachable!("new é tratado antes de montar o projeto"),
        Command::State => crate::state::run(root, fmt, cli.filter.as_deref(), cli.full),
        Command::Log => log_command(root, fmt, cli.filter.as_deref()),
        Command::Filmstrip => crate::filmstrip::run(
            root,
            cli.seed,
            cli.frame_list.as_deref(),
            &cli.out,
            cli.overlay,
            cli.select,
        ),
        Command::Ascii => crate::ascii::run(
            root,
            cli.seed,
            cli.frame,
            cli.frames,
            cli.overlay,
            cli.select,
        ),
        Command::Diff => crate::diff::run(
            cli.diff.first().map(|path| path.as_path()),
            cli.diff.get(1).map(|path| path.as_path()),
            cli.out_set.then_some(cli.out.as_path()),
            fmt,
        ),
        Command::Profile => crate::profile::run(
            root,
            cli.seed,
            if cli.frames_set { cli.frames } else { 120 },
            fmt,
        ),
        Command::Bench => crate::profile::bench(
            root,
            cli.seed,
            if cli.frames_set { cli.frames } else { 300 },
            fmt,
        ),
        Command::Replay => crate::replay::run(
            root,
            fmt,
            cli.replay.as_deref(),
            cli.seed_set.then_some(cli.seed),
            cli.frames_set.then_some(cli.frames),
        ),
        Command::Run | Command::Screenshot => {
            let mut project = Project::build(root, cli.seed)?;
            if cli.overlay {
                project.set_overlay(cli.select);
            }
            if cli.record {
                project.start_recording(&cli.out)?;
            }
            if cli.log {
                project.events = EventBus::new(100_000);
                let subscription = project.events.subscribe();
                project.run_frames(cli.frames)?;
                let events = project.events.drain(subscription);
                crate::log::append(&crate::log::default_path(root), &events)?;
            } else {
                project.run_frames(cli.frames)?;
            }
            if cli.record {
                project.finish_recording()?;
            }
            if matches!(cli.command, Command::Screenshot) {
                project.save_png(&cli.out)?;
            }
            Ok(0)
        }
    }
}

/// `engine log`: consulta a trilha JSONL, sem tocar na simulação.
fn log_command(root: &Path, fmt: &dyn Formatter, filter: Option<&str>) -> Result<i32, EngineError> {
    let filter = crate::log::LogFilter::parse(filter)?;
    let rows = crate::log::read(&crate::log::default_path(root), &filter)?;
    print!("{}", fmt.format("events", &cli::tables::events(rows)));
    Ok(0)
}
