//! CLI `engine plugin ...` para plugins nativos oficiais (ENG-12-02).

use std::path::Path;

use api::{EngineError, Formatter, Value};
use cli::EngineConfig;

use crate::plugins;

fn available() -> Vec<&'static str> {
    crate::project_mount::available_features()
}

pub fn info(
    config: &EngineConfig,
    fmt: &dyn Formatter,
    name: &str,
) -> Result<Option<i32>, EngineError> {
    let statuses = plugins::native_statuses(config, &available())?;
    let Some(s) = statuses.into_iter().find(|s| s.name == name) else {
        return Ok(None);
    };
    let table = Value::table(
        vec![
            "name".into(),
            "version".into(),
            "api".into(),
            "requires".into(),
            "feature".into(),
            "available".into(),
            "enabled".into(),
            "description".into(),
            "l0".into(),
            "status".into(),
        ],
        vec![vec![
            Value::s(&s.name),
            Value::s(&s.version),
            Value::s(&s.api),
            Value::s(s.requires.join(",")),
            Value::s(s.feature.clone().unwrap_or_default()),
            Value::Bool(s.available),
            Value::Bool(s.enabled),
            Value::s(&s.description),
            Value::s(s.l0.clone().unwrap_or_default()),
            Value::s(s.error.unwrap_or_else(|| "ok".into())),
        ]],
    );
    print!("{}", fmt.format("plugin", &table));
    Ok(Some(0))
}

pub fn add(root: &Path, _config: &EngineConfig, name: &str) -> Result<Option<i32>, EngineError> {
    let Some(desc) = plugins::find_native(name) else {
        return Ok(None);
    };
    match desc.feature {
        None => println!("plugin: {name} enabled (builtin)"),
        Some(feature) => {
            if !available().contains(&feature) {
                return Err(EngineError::new(
                    "E025",
                    format!("plugin nativo {name} indisponível neste build (feature {feature})"),
                    format!("recompile a engine com --features {feature}"),
                ));
            }
            plugins::write_native_feature(root, feature, true)?;
            println!("plugin: {name} enabled ({feature})");
        }
    }
    Ok(Some(0))
}

pub fn remove(root: &Path, config: &EngineConfig, name: &str) -> Result<Option<i32>, EngineError> {
    let Some(desc) = plugins::find_native(name) else {
        return Ok(None);
    };
    let Some(feature) = desc.feature else {
        return Err(EngineError::new(
            "E097",
            format!("plugin nativo {name} é embutido e não pode ser removido"),
            "a capacidade faz parte do build base",
        ));
    };
    let in_features = config.features.iter().any(|f| f == feature);
    let in_plugins = config
        .plugins
        .enabled
        .iter()
        .any(|f| f == name || f == feature);
    if !in_features && !in_plugins {
        return Err(EngineError::new(
            "E097",
            format!("plugin nativo {name} não está habilitado"),
            "use engine plugin list para ver os plugins ativos",
        ));
    }
    if in_features {
        plugins::write_native_feature(root, feature, false)?;
    }
    if in_plugins {
        let enabled: Vec<String> = config
            .plugins
            .enabled
            .iter()
            .filter(|f| f.as_str() != name && f.as_str() != feature)
            .cloned()
            .collect();
        plugins::write_enabled(root, &enabled)?;
    }
    println!("plugin: {name} disabled");
    Ok(Some(0))
}

pub fn append_rows(config: &EngineConfig, rows: &mut Vec<Vec<Value>>) -> Result<(), EngineError> {
    for s in plugins::native_statuses(config, &available())? {
        let status = s.error.unwrap_or_else(|| {
            if s.available {
                "ok".into()
            } else {
                "unavailable".into()
            }
        });
        rows.push(vec![
            Value::s(&s.name),
            Value::s(&s.version),
            Value::s(&s.api),
            Value::Bool(s.enabled),
            Value::s("native"),
            Value::Bool(false),
            Value::s(status),
        ]);
    }
    Ok(())
}
