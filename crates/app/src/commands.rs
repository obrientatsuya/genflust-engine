//! Execução dos comandos (ENGINE_VISION2 §5): valida flags, monta o
//! Formatter com orçamento (`--budget`/`--full`/`--page`) e delega o dispatch.
//! Silêncio no sucesso (R13) e erros estruturados.

use std::path::{Path, PathBuf};

use api::{EngineError, Formatter};
use cli::{Cli, Command, formatter, report_error};

#[cfg(feature = "desktop")]
use crate::Project;
use crate::budget::BudgetFormatter;

/// Executa o comando parseado; devolve o exit code (0 ok, 1 erro, 2 uso).
pub fn execute(cli: Cli, root: PathBuf) -> i32 {
    let base = formatter(&cli.format);
    let default_budget = match cli.command {
        Command::Map => 300,
        Command::Resume => 400,
        _ => crate::budget::DEFAULT_BUDGET,
    };
    let budget = if cli.budget_set {
        cli.budget
    } else {
        default_budget
    };
    let fmt: Box<dyn Formatter> = if matches!(cli.command, Command::Api) && cli.emit.is_some() {
        base
    } else {
        Box::new(BudgetFormatter::new(base, budget, cli.full, cli.page))
    };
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
            Command::Run
                | Command::Screenshot
                | Command::Filmstrip
                | Command::Ascii
                | Command::Live
                | Command::Record
        )
    {
        return report_error(
            &EngineError::new(
                "E110",
                "--overlay só é válido com run, screenshot, filmstrip, ascii, live ou record",
                "use engine screenshot --overlay ou remova --overlay",
            ),
            fmt.as_ref(),
        );
    }
    if cli.sound && !matches!(cli.command, Command::Live) {
        return report_error(
            &EngineError::new(
                "E145",
                "--sound só é válido com live",
                "use engine live --sound ou remova --sound",
            ),
            fmt.as_ref(),
        );
    }
    if cli.since && !matches!(cli.command, Command::State | Command::Log) {
        return report_error(
            &EngineError::new(
                "E142",
                "--since last só é válido com state ou log",
                "use engine state --since last ou engine log --since last",
            ),
            fmt.as_ref(),
        );
    }
    if (cli.theme.is_some() || cli.calm) && !matches!(cli.command, Command::Live) {
        return report_error(
            &EngineError::new(
                "E145",
                "--theme/--calm só são válidos com live",
                "use engine live --theme neon --calm",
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
        return match crate::newcmd::run(
            &root,
            cli.name.as_deref().unwrap_or(""),
            cli.template.as_deref(),
        ) {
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
    match crate::dispatch::run(cli, &root, fmt.as_ref()) {
        Ok(code) => code,
        Err(e) => report_error(&e, fmt.as_ref()),
    }
}

/// Modo janela (feature `desktop`); sem feature o build headless responde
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
