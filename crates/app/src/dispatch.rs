//! Dispatch dos comandos do CLI (ENGINE_VISION2 §5): funções diretas no core
//! do `app`, sem subprocesso. Separado de `commands.rs` para manter módulos
//! pequenos (R1).

use std::path::Path;

use api::{EngineError, Formatter};
use cli::{Cli, Command};
use events::EventBus;

use crate::Project;

pub(crate) fn run(cli: Cli, root: &Path, fmt: &dyn Formatter) -> Result<i32, EngineError> {
    if cli.record && !matches!(cli.command, Command::Run) {
        return Err(EngineError::new(
            "E108",
            "--record is only valid with run",
            "use engine run --record (headless or with --window)",
        ));
    }
    match cli.command {
        Command::Check => crate::check::run(root, fmt),
        Command::Build => {
            crate::build_cmd::run(root, fmt, cli.target.as_deref(), cli.profile.as_deref())
        }
        Command::Board => crate::board::run(root, fmt, cli.out_set.then_some(cli.out.as_path())),
        Command::Net => crate::net_cli::run(root, fmt, &cli),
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
        Command::Map => crate::map_cmd::run(root, fmt),
        Command::Assets => crate::assets_cmd::run(root, fmt, cli.full),
        Command::Art => crate::art_cmd::run(
            root,
            fmt,
            cli.action.as_deref(),
            cli.action_arg.as_deref(),
            &cli.extra,
        ),
        Command::Scaffold => {
            crate::scaffold_cmd::run(root, fmt, cli.action.as_deref(), cli.action_arg.as_deref())
        }
        Command::Edit => crate::edit_cmd::run(
            root,
            cli.action.as_deref(),
            cli.action_arg.as_deref(),
            cli.size.as_deref(),
            cli.import.as_deref(),
            if cli.frames_set { cli.frames as u32 } else { 1 },
        ),
        Command::Status => {
            println!("{}", crate::journal::status_line(root)?);
            Ok(0)
        }
        Command::Resume => {
            let value = crate::journal::resume_value(root)?;
            print!("{}", fmt.format("resume", &value));
            Ok(0)
        }
        Command::Docs => crate::docs_cmd::docs(root, fmt, &cli.query),
        Command::Examples => crate::docs_cmd::examples(fmt, &cli.query),
        Command::Search => crate::search_cmd::search(fmt, &cli.query),
        Command::Telemetry => telemetry_command(root, fmt, cli.action.as_deref(), &cli),
        Command::Mcp => {
            crate::mcp_cmd::run(root, fmt, cli.action.as_deref(), cli.action_arg.as_deref())
        }
        Command::Record => crate::record::run(
            root,
            cli.seed,
            cli.frames,
            cli.frames_set,
            cli.fps,
            cli.scale,
            cli.overlay,
            cli.select,
            &cli.out,
        ),
        Command::Live => crate::live_cmd::run(
            root,
            fmt,
            cli.seed,
            cli.frames_set.then_some(cli.frames),
            cli.timeout_ms,
            cli.overlay,
            cli.select,
            cli.theme.as_deref(),
            cli.calm,
            cli.sound,
            cli.out_set.then_some(cli.out.as_path()),
        ),
        Command::New => unreachable!("new is handled before mounting the project"),
        Command::State => crate::state::run(root, fmt, cli.filter.as_deref(), cli.full, cli.since),
        Command::Log => log_command(root, fmt, cli.filter.as_deref(), cli.since),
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

fn telemetry_command(
    root: &Path,
    fmt: &dyn Formatter,
    action: Option<&str>,
    cli: &Cli,
) -> Result<i32, EngineError> {
    match action {
        Some("on") => {
            crate::telemetry::set_enabled(root, true)?;
            println!("telemetry: on");
            Ok(0)
        }
        Some("off") => {
            crate::telemetry::set_enabled(root, false)?;
            println!("telemetry: off");
            Ok(0)
        }
        Some("export") => {
            crate::telemetry::export(root, fmt, cli.out_set.then_some(cli.out.as_path()))
        }
        Some(other) => Err(EngineError::new(
            "E143",
            format!("invalid telemetry action: {other}"),
            "use engine telemetry on|off|export",
        )),
        None => Err(EngineError::new(
            "E143",
            "telemetry requires on|off|export",
            "use engine telemetry on|off|export",
        )),
    }
}

/// `engine log`: consulta trilha JSONL, sem tocar na simulação.
fn log_command(
    root: &Path,
    fmt: &dyn Formatter,
    filter: Option<&str>,
    since: bool,
) -> Result<i32, EngineError> {
    let filter = crate::log::LogFilter::parse(filter)?;
    let path = crate::log::default_path(root);
    let rows = if since {
        crate::log::read_since(&path, &filter)?
    } else {
        crate::log::read(&path, &filter)?
    };
    print!("{}", fmt.format("events", &cli::tables::events(rows)));
    Ok(0)
}
