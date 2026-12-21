//! `engine plugin add|rm|list|info [nome]` (ENG-04-10-S02): gerencia a lista
//! habilitada em `engine.toml` e mostra manifest/estado validado.

use std::path::Path;

use api::{EngineError, Formatter, Value};

use crate::plugins::{self, PluginStatus};

#[path = "plugincmd_native.rs"]
mod native_cli;

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    action: Option<&str>,
    name: Option<&str>,
) -> Result<i32, EngineError> {
    let action = action.ok_or_else(|| usage("plugin exige add|rm|list|info"))?;
    let config = cli::EngineConfig::load(root)?;
    match action {
        "list" => list(root, fmt, &config),
        "info" => {
            let name = require_name(name)?;
            if let Some(code) = native_cli::info(&config, fmt, name)? {
                return Ok(code);
            }
            info(root, fmt, &config, name)
        }
        "add" => {
            let name = require_name(name)?;
            if let Some(code) = native_cli::add(root, &config, name)? {
                crate::lsp::sync(root)?;
                return Ok(code);
            }
            add(root, fmt, &config, name)
        }
        "rm" => {
            let name = require_name(name)?;
            if let Some(code) = native_cli::remove(root, &config, name)? {
                crate::lsp::sync(root)?;
                return Ok(code);
            }
            remove(root, fmt, &config, name)
        }
        other => Err(usage(&format!(
            "ação de plugin inválida: {other} (use add|rm|list|info)"
        ))),
    }
}

fn require_name(name: Option<&str>) -> Result<&str, EngineError> {
    name.ok_or_else(|| usage("plugin exige um nome: engine plugin add <nome>"))
}

fn usage(msg: &str) -> EngineError {
    EngineError::new(
        "E097",
        msg.to_string(),
        "use engine plugin add|rm|list|info <nome>",
    )
    .at("cli", 0)
}

fn list(root: &Path, fmt: &dyn Formatter, config: &cli::EngineConfig) -> Result<i32, EngineError> {
    let statuses = plugins::statuses(root, config)?;
    let mut rows: Vec<Vec<Value>> = statuses.iter().map(status_row).collect();
    native_cli::append_rows(config, &mut rows)?;
    let table = Value::table(
        vec![
            "name".into(),
            "version".into(),
            "api".into(),
            "enabled".into(),
            "fs".into(),
            "optional".into(),
            "status".into(),
        ],
        rows,
    );
    print!("{}", fmt.format("plugins", &table));
    Ok(0)
}

fn status_row(s: &PluginStatus) -> Vec<Value> {
    vec![
        Value::s(&s.name),
        Value::s(&s.manifest.version),
        Value::s(&s.manifest.api),
        Value::Bool(s.enabled),
        Value::s(&s.manifest.permissions.fs),
        Value::Bool(s.manifest.optional),
        Value::s(s.error.clone().unwrap_or_else(|| "ok".into())),
    ]
}

fn info(
    root: &Path,
    fmt: &dyn Formatter,
    config: &cli::EngineConfig,
    name: &str,
) -> Result<i32, EngineError> {
    let status = find_status(root, config, name)?;
    let dir = root.join("plugins").join(name);
    let row = vec![vec![
        Value::s(&status.name),
        Value::s(&status.manifest.version),
        Value::s(&status.manifest.api),
        Value::s(status.manifest.requires.join(",")),
        Value::s(&status.manifest.permissions.fs),
        Value::Bool(status.manifest.optional),
        Value::Bool(status.enabled),
        Value::s(&status.manifest.entry),
        Value::s(status.manifest.l0.clone().unwrap_or_default()),
        Value::Bool(dir.join("docs").is_dir()),
        Value::Bool(dir.join("examples").is_dir()),
        Value::Bool(dir.join("engine.d.luau").is_file() || dir.join("types.d.luau").is_file()),
        Value::s(status.error.clone().unwrap_or_else(|| "ok".into())),
    ]];
    let table = Value::table(
        vec![
            "name".into(),
            "version".into(),
            "api".into(),
            "requires".into(),
            "fs".into(),
            "optional".into(),
            "enabled".into(),
            "entry".into(),
            "l0".into(),
            "docs".into(),
            "examples".into(),
            "types".into(),
            "status".into(),
        ],
        row,
    );
    print!("{}", fmt.format("plugin", &table));
    Ok(0)
}

fn add(
    root: &Path,
    fmt: &dyn Formatter,
    config: &cli::EngineConfig,
    name: &str,
) -> Result<i32, EngineError> {
    let status = find_status(root, config, name)?;
    if let Some(err) = status.error {
        return Err(EngineError::new(
            "E091",
            format!("plugin {name} inválido: {err}"),
            format!("corrija plugins/{name}/plugin.toml antes de habilitar"),
        ));
    }
    if !status.enabled {
        let mut enabled = config.plugins.enabled.clone();
        enabled.push(name.to_string());
        plugins::write_enabled(root, &enabled)?;
    }
    crate::lsp::sync(root)?;
    println!("plugin: {name} enabled");
    let _ = (root, fmt);
    Ok(0)
}

fn remove(
    root: &Path,
    fmt: &dyn Formatter,
    config: &cli::EngineConfig,
    name: &str,
) -> Result<i32, EngineError> {
    if !config.plugins.enabled.iter().any(|n| n == name) {
        let installed = plugins::scan_manifests(root)?;
        if !installed.contains_key(name) {
            return Err(EngineError::new(
                "E094",
                format!("plugin não instalado: {name}"),
                format!("crie plugins/{name}/plugin.toml ou use engine plugin list"),
            ));
        }
        return Err(EngineError::new(
            "E097",
            format!("plugin não está habilitado: {name}"),
            "use engine plugin list para ver os habilitados",
        ));
    }
    let enabled: Vec<String> = config
        .plugins
        .enabled
        .iter()
        .filter(|n| n.as_str() != name)
        .cloned()
        .collect();
    plugins::write_enabled(root, &enabled)?;
    crate::lsp::sync(root)?;
    println!("plugin: {name} disabled");
    let _ = fmt;
    Ok(0)
}

fn find_status(
    root: &Path,
    config: &cli::EngineConfig,
    name: &str,
) -> Result<PluginStatus, EngineError> {
    let statuses = plugins::statuses(root, config)?;
    if let Some(found) = statuses.iter().find(|s| s.name == name) {
        return Ok(found.clone());
    }
    let names: Vec<&str> = statuses.iter().map(|s| s.name.as_str()).collect();
    let hint = crate::suggest::suggestion(name, &names);
    Err(EngineError::new(
        "E094",
        format!("plugin não encontrado: {name}"),
        if hint.is_empty() {
            format!("crie plugins/{name}/plugin.toml ou use engine plugin list")
        } else {
            format!("{hint}; ou use engine plugin list")
        },
    ))
}
