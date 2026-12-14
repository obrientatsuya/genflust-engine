//! `engine cycle` (§4.1/§4.13/§5): check → run headless → expectativas →
//! resumo. Etapas são funções diretas (sem subprocesso) e param na falha.

use std::path::Path;

use api::{Formatter, Value};
use cli::errors_value;
use core::DEFAULT_SEED;
use events::EventBus;

/// Executa o ciclo completo e devolve o exit code (0 ok, 1 falha).
pub fn run(root: &Path, fmt: &dyn Formatter, specs: &[String], frames: u64) -> i32 {
    let mut events = EventBus::default();
    let (errors, _missing) = match crate::check::collect_check(root, &mut events, DEFAULT_SEED) {
        Ok(result) => result,
        Err(e) => return cli::report_error(&e, fmt),
    };
    if !errors.is_empty() {
        let _ = crate::journal::record_cycle(
            root,
            false,
            &errors,
            0,
            crate::testcmd::scenario_count(root),
            &[],
        );
        crate::telemetry::record_error(root, &errors);
        crate::telemetry::record_cycle(root, false, errors.len() as u64);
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
        return 1;
    }
    match crate::testcmd::collect(root, specs, frames, Some(Path::new("out/cycle.png"))) {
        Ok(failures) if failures.is_empty() => {
            let total = crate::testcmd::scenario_count(root);
            let _ = crate::journal::record_cycle(root, true, &[], total, total, &[]);
            crate::telemetry::record_cycle(root, true, 0);
            println!("cycle: ok");
            let enabled = cli::EngineConfig::load(root)
                .map(|c| c.auto.checkpoint)
                .unwrap_or(true);
            match crate::gitcheckpoint::checkpoint(root, enabled) {
                Ok(crate::gitcheckpoint::CheckpointOutcome::Committed { commit, branch }) => {
                    let short = commit.chars().take(8).collect::<String>();
                    println!("checkpoint: {branch} {short}");
                }
                Ok(crate::gitcheckpoint::CheckpointOutcome::Skipped { reason, detail })
                    if matches!(reason, "branch_busy" | "conflict") =>
                {
                    eprintln!("checkpoint: pulado ({reason}: {detail})");
                }
                Ok(_) => {}
                Err(e) => eprintln!("checkpoint: pulado ({}: {})", e.code, e.msg),
            }
            0
        }
        Ok(failures) => {
            let total = if specs.is_empty() {
                crate::testcmd::scenario_count(root)
            } else {
                specs.len() as u64
            };
            let passed = total.saturating_sub(failures.len() as u64);
            let _ = crate::journal::record_cycle(root, false, &[], passed, total, &failures);
            let errors: Vec<api::EngineError> = failures
                .iter()
                .map(|f| {
                    api::EngineError::new(
                        "TEST",
                        format!("{}: expected {} actual {}", f.test, f.expected, f.actual),
                        "ajuste comportamento ou expectativa",
                    )
                })
                .collect();
            crate::telemetry::record_error(root, &errors);
            crate::telemetry::record_cycle(root, false, failures.len() as u64);
            crate::testcmd::print_failures(&failures, fmt);
            1
        }
        Err(e) => cli::report_error(&e, fmt),
    }
}
