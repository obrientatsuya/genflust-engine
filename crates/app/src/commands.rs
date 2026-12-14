//! Execução dos comandos da fase 1 (ENGINE_VISION2 §5): `run`, `screenshot`,
//! `check`. Silêncio no sucesso (R13); erro = tabela TOON com
//! `code/file/line/msg/fix`. A composição concreta fica aqui no `app`.

use std::path::{Path, PathBuf};

use api::{EngineError, EventSink, Formatter, Value};
use cli::{Cli, Command, EngineConfig, errors_value, formatter, report_error};
use core::DEFAULT_SEED;
use events::EventBus;

use crate::{
    Project,
    project::{project_path, validate_world},
};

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
        Command::Check => check(root, fmt),
        Command::State => crate::state::run(root, fmt, cli.filter.as_deref(), cli.full),
        Command::Log => log_command(root, fmt, cli.filter.as_deref()),
        Command::Filmstrip => {
            crate::filmstrip::run(root, cli.seed, cli.frame_list.as_deref(), &cli.out)
        }
        Command::Ascii => crate::ascii::run(root, cli.seed, cli.frame, cli.frames),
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

/// `engine check`: config + cena + script + assets; falta de arte é aviso,
/// nunca erro (placeholders são primeira classe, §4.8).
fn check(root: &Path, fmt: &dyn Formatter) -> Result<i32, EngineError> {
    let mut events = EventBus::default();
    let (errors, missing) = collect_check(root, &mut events, DEFAULT_SEED)?;
    if !errors.is_empty() {
        let rows = errors
            .iter()
            .map(|e| {
                vec![
                    Value::s(e.code),
                    Value::s(&e.file),
                    Value::i(e.line as i64),
                    Value::s(&e.msg),
                    Value::s(&e.fix),
                ]
            })
            .collect();
        eprint!("{}", fmt.format("errors", &errors_value(rows)));
        return Ok(1);
    }
    if !missing.is_empty() {
        print!(
            "{}",
            fmt.format("missing_assets", &cli::tables::missing_assets(&missing))
        );
    }
    println!("check: ok");
    Ok(0)
}

/// Valida sem imprimir e publica eventos de observação (check/erro/asset).
pub fn collect_check(
    root: &Path,
    events: &mut EventBus,
    seed: u64,
) -> Result<(Vec<EngineError>, Vec<String>), EngineError> {
    let mut errors: Vec<EngineError> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    errors.extend(asset_errors(root));

    let mut script_failed = false;
    match Project::build(root, seed) {
        Ok(project) => {
            errors.extend(validate_world(&project.world.lock().expect("poisoned")));
            let world = project.world.lock().expect("poisoned");
            let registry = project.registry.lock().expect("poisoned");
            missing = crate::observe::missing_assets(&world, &registry);
        }
        Err(e) if e.code == "E050" => {
            script_failed = true;
            errors.push(e);
        }
        Err(e) if e.code != "E100" => errors.push(e),
        Err(_) => {}
    }
    if !script_failed {
        errors.extend(crate::analyze::type_errors(root));
    }

    missing.sort();
    missing.dedup();

    for error in &errors {
        events.emit(
            "error",
            Value::map(vec![
                ("code".into(), Value::s(error.code)),
                ("file".into(), Value::s(&error.file)),
                ("line".into(), Value::i(error.line as i64)),
                ("msg".into(), Value::s(&error.msg)),
                ("fix".into(), Value::s(&error.fix)),
            ]),
        )?;
    }
    for name in &missing {
        events.emit(
            "missing_asset",
            Value::map(vec![("name".into(), Value::s(name))]),
        )?;
    }
    if errors.is_empty() {
        events.emit(
            "check_ok",
            Value::map(vec![("missing".into(), Value::i(missing.len() as i64))]),
        )?;
    } else {
        events.emit(
            "check_fail",
            Value::map(vec![
                ("errors".into(), Value::i(errors.len() as i64)),
                ("missing".into(), Value::i(missing.len() as i64)),
            ]),
        )?;
    }

    Ok((errors, missing))
}

/// Todos os erros de arquivo em `assets/` (não para no primeiro) — R18: o
/// diagnóstico nunca esconde problemas além do primeiro (T1).
fn asset_errors(root: &Path) -> Vec<EngineError> {
    let assets_dir = root.join("assets");
    if !assets_dir.is_dir() {
        return Vec::new();
    }
    let palette = EngineConfig::load(root)
        .ok()
        .and_then(|c| c.palette)
        .and_then(|p| project_path(root, &p).ok())
        .and_then(|p| gfx::Palette::load(&p).ok())
        .unwrap_or_default();
    let mut registry = assets::Registry::new();
    match registry.load_dir(&assets_dir, &palette) {
        Ok(file_errors) => file_errors,
        Err(e) => vec![e],
    }
}
