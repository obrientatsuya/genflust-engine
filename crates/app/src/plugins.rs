//! Host de plugins Luau (§3.5/ENG-04-10): carrega plugins habilitados em
//! ordem topológica de dependências, mede permissão fs e distingue falha
//! obrigatória (pausa com diagnóstico) de opcional (desativa e segue).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::native_host::NativePluginHost;
use api::EngineError;

#[path = "plugins_manifest.rs"]
mod manifest;
#[path = "plugins_native.rs"]
mod native;
#[path = "plugins_pak.rs"]
mod pak_impl;

pub use manifest::{PluginManifest, scan_manifests, validate_manifest};
pub use native::{
    find_desc as find_native, statuses as native_statuses, validate_native,
    write_feature as write_native_feature,
};

#[derive(Debug, Clone)]
pub struct PluginStatus {
    pub name: String,
    pub manifest: PluginManifest,
    pub enabled: bool,
    pub error: Option<String>,
}

#[derive(Debug, Default)]
pub struct PluginHost {
    pub loaded: Vec<String>,
    pub disabled: Vec<(String, String)>,
    pub native: NativePluginHost,
}

impl PluginHost {
    pub fn load(
        root: &Path,
        config: &cli::EngineConfig,
        script: &script::ScriptHost,
    ) -> Result<Self, EngineError> {
        let enabled = &config.plugins.enabled;
        let native = NativePluginHost::load(config, &crate::project_mount::available_features())?;
        let mut host = Self {
            native,
            ..Self::default()
        };
        if enabled.is_empty() {
            return Ok(host);
        }
        let installed = scan_manifests(root)?;
        let order = resolve_order(enabled, &installed)?;
        for name in order {
            let Some((dir, manifest)) = installed.get(&name) else {
                return Err(EngineError::new(
                    "E094",
                    format!("plugin habilitado não encontrado: {name}"),
                    format!("crie plugins/{name}/plugin.toml ou remova de [plugins] enabled"),
                ));
            };
            if let Err(err) = validate_manifest(root, dir, manifest) {
                if manifest.optional {
                    host.disabled
                        .push((name, format!("{}: {}", err.code, err.msg)));
                    continue;
                }
                return Err(err);
            }
            let allow_fs = manifest.permissions.fs == "project";
            let entry = dir.join(&manifest.entry);
            if let Err(err) = script.run_plugin(&entry, &name, allow_fs) {
                if manifest.optional {
                    host.disabled
                        .push((name, format!("{}: {}", err.code, err.msg)));
                    continue;
                }
                if err.code != "E092" {
                    // Binding estruturado do plugin (E020, E016, ...) preserva
                    // o code/fix real; só o erro genérico de script vira E092.
                    return Err(err);
                }
                return Err(EngineError::new(
                    "E092",
                    format!("plugin obrigatório {name} falhou: {}", err.msg),
                    format!(
                        "corrija plugins/{name}/{} ou marque optional = true no manifest",
                        manifest.entry
                    ),
                ));
            }
            host.loaded.push(name);
        }
        Ok(host)
    }
}

/// Ordem topológica estável das dependências dos plugins habilitados.
pub fn resolve_order(
    enabled: &[String],
    installed: &BTreeMap<String, (PathBuf, PluginManifest)>,
) -> Result<Vec<String>, EngineError> {
    let mut order = Vec::new();
    let mut state: BTreeMap<String, u8> = BTreeMap::new();
    let mut requested: Vec<String> = enabled.to_vec();
    requested.sort();
    requested.dedup();
    for name in &requested {
        let mut visiting = Vec::new();
        visit(name, &mut visiting, installed, &mut state, &mut order)?;
    }
    Ok(order)
}

fn visit(
    name: &str,
    stack: &mut Vec<String>,
    installed: &BTreeMap<String, (PathBuf, PluginManifest)>,
    state: &mut BTreeMap<String, u8>,
    order: &mut Vec<String>,
) -> Result<(), EngineError> {
    match state.get(name).copied() {
        Some(2) => return Ok(()),
        Some(1) => {
            stack.push(name.to_string());
            let cycle = stack.join(" -> ");
            return Err(EngineError::new(
                "E095",
                format!("dependência cíclica entre plugins: {cycle}"),
                "remova o ciclo em requires nos plugin.toml",
            ));
        }
        _ => {}
    }
    let Some((_, manifest)) = installed.get(name) else {
        if stack.is_empty() {
            return Ok(()); // tratado depois como plugin habilitado ausente
        }
        return Err(EngineError::new(
            "E094",
            format!("dependência de plugin ausente: {name}"),
            format!("instale plugins/{name} ou remova de requires"),
        ));
    };
    state.insert(name.to_string(), 1);
    stack.push(name.to_string());
    for dep in &manifest.requires {
        visit(dep, stack, installed, state, order)?;
    }
    stack.pop();
    state.insert(name.to_string(), 2);
    order.push(name.to_string());
    Ok(())
}

/// Lista plugins instalados com estado de habilitação/validação.
pub fn statuses(root: &Path, config: &cli::EngineConfig) -> Result<Vec<PluginStatus>, EngineError> {
    let installed = scan_manifests(root)?;
    let enabled: Vec<&String> = config.plugins.enabled.iter().collect();
    Ok(installed
        .into_iter()
        .map(|(name, (dir, manifest))| {
            let is_enabled = enabled.contains(&&name);
            let error = validate_manifest(root, &dir, &manifest)
                .err()
                .map(|e| e.msg);
            PluginStatus {
                name,
                manifest,
                enabled: is_enabled,
                error,
            }
        })
        .collect())
}

/// Atualiza `[plugins] enabled` em engine.toml (ordem estável).
pub fn write_enabled(root: &Path, enabled: &[String]) -> Result<(), EngineError> {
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
    let mut sorted = enabled.to_vec();
    sorted.sort();
    sorted.dedup();
    let table = value.as_table_mut().ok_or_else(|| {
        EngineError::new("E021", "engine.toml inválido", "espere uma tabela TOML")
    })?;
    let plugins = table
        .entry("plugins".to_string())
        .or_insert_with(|| toml::Value::Table(toml::map::Map::new()));
    let ptable = plugins.as_table_mut().ok_or_else(|| {
        EngineError::new(
            "E021",
            "[plugins] inválido",
            "use uma tabela [plugins] enabled = []",
        )
    })?;
    ptable.insert(
        "enabled".into(),
        toml::Value::Array(sorted.into_iter().map(toml::Value::String).collect()),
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
