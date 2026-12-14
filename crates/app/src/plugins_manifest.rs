//! Manifest `plugin.toml` e validação de plugin Luau (§3.5/ENG-04-10-S01):
//! schema/versão/api, nome/pasta, permissão fs = none|project, entry e l0.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use api::EngineError;
use schema::{ENGINE_API_VERSION, PLUGIN_SCHEMA, SchemaKind, Version, VersionReq};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginPermissions {
    #[serde(default = "default_fs")]
    pub fs: String,
}

impl Default for PluginPermissions {
    fn default() -> Self {
        Self { fs: default_fs() }
    }
}

fn default_fs() -> String {
    "none".into()
}

fn default_schema() -> u32 {
    PLUGIN_SCHEMA
}

fn default_entry() -> String {
    "init.luau".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub name: String,
    pub version: String,
    /// Faixa compatível com a API da engine (ex.: `^0.1`).
    pub api: String,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default = "default_entry")]
    pub entry: String,
    #[serde(default)]
    pub permissions: PluginPermissions,
    /// Plugin opcional: falha desativa a ferramenta sem pausar o jogo.
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub l0: Option<String>,
    /// Tools MCP opcionais registradas pelo plugin (`[[tool]]`, só com plugin ativo).
    #[serde(default, rename = "tool", alias = "tools")]
    pub tools: Vec<PluginToolEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginToolEntry {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub entry: Option<String>,
}

/// Lê todos os manifests instalados (`plugins/<name>/plugin.toml`).
pub fn scan_manifests(
    root: &Path,
) -> Result<BTreeMap<String, (PathBuf, PluginManifest)>, EngineError> {
    let dir = root.join("plugins");
    let mut out = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(out);
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for plugin_dir in dirs {
        let manifest_path = plugin_dir.join("plugin.toml");
        if !manifest_path.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&manifest_path).map_err(|e| {
            EngineError::new(
                "E090",
                format!("não consegui ler {}: {e}", manifest_path.display()),
                "verifique permissões do plugin.toml",
            )
        })?;
        let manifest: PluginManifest = toml::from_str(&text).map_err(|e| {
            EngineError::new(
                "E090",
                format!("plugin.toml inválido em {}: {e}", plugin_dir.display()),
                "use schema = 1, name, version, api, [permissions] fs",
            )
            .at(manifest_path.display().to_string(), 0)
        })?;
        let dir_name = plugin_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        out.insert(dir_name, (plugin_dir, manifest));
    }
    Ok(out)
}

/// Valida manifest e arquivos mínimos do plugin.
pub fn validate_manifest(
    root: &Path,
    dir: &Path,
    manifest: &PluginManifest,
) -> Result<(), EngineError> {
    let file = format!(
        "plugins/{}/plugin.toml",
        dir.file_name().and_then(|n| n.to_str()).unwrap_or("?")
    );
    if manifest.schema != PLUGIN_SCHEMA {
        let err_msg = schema::check_schema_version(SchemaKind::Plugin, manifest.schema)
            .err()
            .unwrap_or_else(|| "plugin schema incompatível".to_string());
        let hint =
            schema::migration_hint(SchemaKind::Plugin, manifest.schema).unwrap_or("use schema = 1");
        return Err(EngineError::new("E091", err_msg, hint).at(&file, 0));
    }
    if !is_plugin_name(&manifest.name) {
        return Err(EngineError::new(
            "E091",
            format!("nome de plugin inválido: {}", manifest.name),
            "use lower_snake_case (a-z, 0-9, _) começando com letra",
        )
        .at(&file, 0));
    }
    let dir_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    if manifest.name != dir_name {
        return Err(EngineError::new(
            "E091",
            format!(
                "plugin name '{}' difere da pasta '{dir_name}'",
                manifest.name
            ),
            "renomeie a pasta ou ajuste name no plugin.toml",
        )
        .at(&file, 0));
    }
    Version::parse(&manifest.version).map_err(|e| {
        EngineError::new("E091", format!("version inválida: {e}"), "use semver x.y.z").at(&file, 0)
    })?;
    let req = VersionReq::parse(&manifest.api).map_err(|e| {
        EngineError::new(
            "E091",
            format!("api inválida: {e}"),
            "use ^0.1 ou >=0.1,<0.2",
        )
        .at(&file, 0)
    })?;
    if !req.matches(ENGINE_API_VERSION) {
        return Err(EngineError::new(
            "E096",
            format!(
                "plugin {} exige api {} (engine atual {})",
                manifest.name, manifest.api, ENGINE_API_VERSION
            ),
            "atualize o plugin ou use uma faixa de api compatível",
        )
        .at(&file, 0));
    }
    if !matches!(manifest.permissions.fs.as_str(), "none" | "project") {
        return Err(EngineError::new(
            "E091",
            format!("permissão fs inválida: {}", manifest.permissions.fs),
            "use [permissions] fs = \"none\" ou \"project\"",
        )
        .at(&file, 0));
    }
    if manifest.requires.iter().any(|r| r == &manifest.name) {
        return Err(EngineError::new(
            "E095",
            format!("plugin {} depende de si mesmo", manifest.name),
            "remova o self-require",
        )
        .at(&file, 0));
    }
    if manifest.entry.contains("..") || manifest.entry.starts_with('/') {
        return Err(EngineError::new(
            "E023",
            format!("entry fora do plugin: {}", manifest.entry),
            "use init.luau ou caminho relativo",
        )
        .at(&file, 0));
    }
    if !dir.join(&manifest.entry).is_file() {
        return Err(EngineError::new(
            "E091",
            format!("entrada do plugin ausente: {}", manifest.entry),
            format!("crie plugins/{}/{}", manifest.name, manifest.entry),
        )
        .at(&file, 0));
    }
    if let Some(l0) = &manifest.l0
        && !root.join("plugins").join(&manifest.name).join(l0).is_file()
    {
        return Err(EngineError::new(
            "E091",
            format!("l0 do plugin ausente: {l0}"),
            "crie o arquivo l0 declarado ou remova o campo",
        )
        .at(&file, 0));
    }
    for tool in &manifest.tools {
        let valid_name = !tool.name.is_empty()
            && tool
                .name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        if !valid_name || tool.description.is_empty() || tool.description.chars().count() >= 100 {
            return Err(EngineError::new(
                "E091",
                format!(
                    "[[tool]] inválida no plugin {}: {}",
                    manifest.name, tool.name
                ),
                "use name com [a-z0-9_.-], description curta (<100 chars)",
            )
            .at(&file, 0));
        }
        let entry = tool.entry.as_deref().unwrap_or(&manifest.entry);
        if entry.contains("..") || entry.starts_with('/') || !dir.join(entry).is_file() {
            return Err(EngineError::new(
                "E091",
                format!("entrada da tool {} ausente: {entry}", tool.name),
                format!(
                    "crie plugins/{}/{} ou ajuste [[tool]] entry",
                    manifest.name, entry
                ),
            )
            .at(&file, 0));
        }
    }
    Ok(())
}

pub fn is_plugin_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}
