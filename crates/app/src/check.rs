//! Comando `engine check`: config + cena + script + assets. Falta de arte
//! ? aviso (placeholders s?o primeira classe, ?4.8), nunca erro.

use std::path::Path;

use api::{EngineError, EventSink, Formatter, Value};
use cli::{EngineConfig, errors_value};
use core::DEFAULT_SEED;
use events::EventBus;

use crate::{
    Project,
    project::{project_path, validate_world},
};

/// `engine check`: config + cena + script + assets; falta de arte é aviso,
/// nunca erro (placeholders são primeira classe, §4.8).
pub fn run(root: &Path, fmt: &dyn Formatter) -> Result<i32, EngineError> {
    let mut events = EventBus::default();
    let (errors, missing) = collect_check(root, &mut events, DEFAULT_SEED)?;
    let _ = crate::journal::record_check(root, &errors);
    crate::telemetry::record_error(root, &errors);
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

    let config = EngineConfig::load(root).ok();
    if let Some(config) = &config
        && let Ok(graph) = crate::datagraph::validate(root, config)
    {
        errors.extend(graph.errors);
    }
    let mut script_failed = false;
    match Project::build(root, seed) {
        Ok(project) => {
            errors.extend(validate_world(&project.world.lock().expect("poisoned")));
            let world = project.world.lock().expect("poisoned");
            let registry = project.registry.lock().expect("poisoned");
            missing = crate::observe::missing_assets(&world, &registry);
            if let Some(config) = &config
                && let Ok(graph) = crate::datagraph::validate(root, config)
            {
                for asset in graph.sprite_assets {
                    if registry.resolve(&asset).is_none() {
                        missing.push(asset);
                    }
                }
            }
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
        errors.extend(crate::lints::lint_errors(root));
    }
    dedup_check_errors(&mut errors);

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

fn dedup_check_errors(errors: &mut Vec<EngineError>) {
    let mut seen = std::collections::BTreeSet::new();
    errors.retain(|e| seen.insert((e.code, e.file.clone(), e.line, e.msg.clone())));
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
    let mut errors = assets::orphan_sidecars(&assets_dir);
    match registry.load_dir(&assets_dir, &palette) {
        Ok(file_errors) => errors.extend(file_errors),
        Err(e) => errors.push(e),
    }
    errors
}
