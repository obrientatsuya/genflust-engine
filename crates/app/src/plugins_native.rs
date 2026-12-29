//! Status e validação de plugins nativos oficiais (ENG-12-02/13).

use std::path::Path;

use api::EngineError;
use cli::EngineConfig;
use registry::native::{self, NATIVE_PLUGINS, NativePluginDesc};

#[derive(Debug, Clone)]
pub struct NativePluginStatus {
    pub name: String,
    pub version: String,
    pub api: String,
    pub requires: Vec<String>,
    pub feature: Option<String>,
    pub description: String,
    pub l0: Option<String>,
    pub available: bool,
    pub enabled: bool,
    pub error: Option<String>,
}

pub fn find_desc(name: &str) -> Option<&'static NativePluginDesc> {
    NATIVE_PLUGINS.iter().find(|d| d.name == name)
}

pub fn statuses(
    config: &EngineConfig,
    available: &[&str],
) -> Result<Vec<NativePluginStatus>, EngineError> {
    let graph_error = native::resolve_selected(
        &config.plugins.enabled,
        &config.features,
        &config.plugins.enabled,
        available,
    )
    .err();
    let mut out: Vec<NativePluginStatus> = NATIVE_PLUGINS
        .iter()
        .map(|desc| {
            let available_bin = native::is_available(desc, available);
            let enabled =
                native::is_enabled(desc, &config.features, &config.plugins.enabled, available);
            let requests_feature = desc.feature.is_some_and(|f| {
                config.features.iter().any(|x| x == f)
                    || config.plugins.enabled.iter().any(|x| x == desc.name)
            });
            let error = if requests_feature && !available_bin {
                Some(format!(
                    "E025: plugin {} exige build com feature {}",
                    desc.name,
                    desc.feature.unwrap_or("?")
                ))
            } else if enabled {
                desc.requires
                    .iter()
                    .find(|dep| {
                        !native::is_enabled(
                            NATIVE_PLUGINS
                                .iter()
                                .find(|p| p.name == **dep)
                                .expect("requires estático válido"),
                            &config.features,
                            &config.plugins.enabled,
                            available,
                        )
                    })
                    .map(|dep| format!("E196: plugin {} exige {} ativo", desc.name, dep))
            } else {
                None
            };
            NativePluginStatus {
                name: desc.name.to_string(),
                version: desc.version.to_string(),
                api: desc.api.to_string(),
                requires: desc.requires.iter().map(|s| (*s).to_string()).collect(),
                feature: desc.feature.map(str::to_string),
                description: desc.description.to_string(),
                l0: desc.l0.map(str::to_string),
                available: available_bin,
                enabled,
                error,
            }
        })
        .collect();
    if let Some(err) = graph_error
        && let Some(first) = out.iter_mut().find(|s| s.enabled && s.error.is_none())
    {
        first.error = Some(format!("{}: {}", err.code, err.msg));
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

pub fn validate_native(config: &EngineConfig, available: &[&str]) -> Result<(), EngineError> {
    for desc in NATIVE_PLUGINS {
        if let Some(feature) = desc.feature
            && config.features.iter().any(|f| f == feature)
            && !available.contains(&feature)
        {
            return Err(EngineError::new(
                "E025",
                format!(
                    "plugin nativo {} exige feature {feature} ausente neste build",
                    desc.name
                ),
                format!("recompile a engine com --features {feature}"),
            ));
        }
    }
    native::resolve_selected(
        &config.plugins.enabled,
        &config.features,
        &config.plugins.enabled,
        available,
    )?;
    Ok(())
}

/// Adiciona/remove uma feature nativa no topo de `engine.toml` (`features`).
pub fn write_feature(root: &Path, feature: &str, add: bool) -> Result<(), EngineError> {
    let path = root.join("engine.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| {
        EngineError::new(
            "E020",
            format!("não consegui ler engine.toml: {e}"),
            "crie engine.toml",
        )
    })?;
    let mut value: toml::Value = toml::from_str(&text).map_err(|e| {
        EngineError::new(
            "E021",
            format!("engine.toml inválido: {e}"),
            "corrija o TOML",
        )
    })?;
    let table = value.as_table_mut().ok_or_else(|| {
        EngineError::new("E021", "engine.toml inválido", "espere uma tabela TOML")
    })?;
    let mut list = table
        .get("features")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if add {
        list.push(feature.to_string());
    } else {
        list.retain(|f| f != feature);
    }
    list.sort();
    list.dedup();
    table.insert(
        "features".into(),
        toml::Value::Array(list.into_iter().map(toml::Value::String).collect()),
    );
    let out = toml::to_string_pretty(&value).map_err(|e| {
        EngineError::new(
            "E021",
            format!("não consegui serializar engine.toml: {e}"),
            "erro interno",
        )
    })?;
    std::fs::write(&path, out).map_err(|e| {
        EngineError::new(
            "E020",
            format!("não consegui gravar engine.toml: {e}"),
            "verifique permissões",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_status_marks_net_plugins_enabled_and_dependency_errors() {
        let mut config = EngineConfig {
            name: "p".into(),
            features: vec!["net".into()],
            ..Default::default()
        };
        let statuses_ok = statuses(&config, &["net"]).unwrap();
        let udp = statuses_ok.iter().find(|s| s.name == "net_udp").unwrap();
        assert!(udp.enabled && udp.error.is_none());
        let session = statuses_ok
            .iter()
            .find(|s| s.name == "net_session")
            .unwrap();
        assert!(session.enabled);
        config.features = vec!["math-q32".into()];
        let statuses_err = statuses(&config, &[]).unwrap();
        let math = statuses_err.iter().find(|s| s.name == "math_q32").unwrap();
        assert!(!math.available && math.error.is_some());
        assert!(validate_native(&doc_config("net"), &[]).is_err());
    }

    fn doc_config(feature: &str) -> EngineConfig {
        EngineConfig {
            name: "p".into(),
            features: vec![feature.into()],
            ..Default::default()
        }
    }
}
