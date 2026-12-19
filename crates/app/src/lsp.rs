//! Luau LSP/type integration (ENG-05-03): one generator for `.luaurc`,
//! `luau-lsp.json`, VS Code definition files and plugin type projections.
//! `check` verifies projection drift and runtime binding/schema divergence.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use api::EngineError;
use cli::EngineConfig;
use schema::SchemaRegistry;

pub const ENGINE_TYPES: &str = "types/engine.d.luau";
pub const LUAURC: &str = ".luaurc";
pub const LSP_CONFIG: &str = "luau-lsp.json";
const VSCODE: &str = ".vscode/settings.json";
const PLUGIN_TYPES_DIR: &str = "types/plugins";
const DEFINITIONS_KEY: &str = "luau-lsp.types.definitionFiles";

pub fn globals(registry: &SchemaRegistry) -> Vec<String> {
    let mut names = BTreeSet::new();
    for f in &registry.functions {
        names.insert(
            if f.module == "global" {
                f.name
            } else {
                f.module
            }
            .to_string(),
        );
    }
    names.into_iter().collect()
}

pub fn luaurc(registry: &SchemaRegistry) -> String {
    let value = serde_json::json!({
        "languageMode": "strict",
        "globals": globals(registry),
    });
    format!("{value}\n")
}

pub fn definitions(root: &Path, config: &EngineConfig) -> Vec<String> {
    let mut defs = BTreeSet::new();
    defs.insert(ENGINE_TYPES.to_string());
    for name in &config.plugins.enabled {
        if plugin_type_source(root, name).is_some() {
            defs.insert(format!("{PLUGIN_TYPES_DIR}/{name}.d.luau"));
        }
    }
    defs.into_iter().collect()
}

pub fn lsp_config(root: &Path, config: &EngineConfig, registry: &SchemaRegistry) -> String {
    let value = serde_json::json!({
        "languageMode": "strict",
        "definitions": definitions(root, config),
        "globals": globals(registry),
    });
    format!(
        "{}\n",
        serde_json::to_string_pretty(&value).unwrap_or_default()
    )
}

/// Source file of a plugin's Luau type contract (`types.d.luau` wins over
/// `engine.d.luau`, both optional).
pub fn plugin_type_source(root: &Path, name: &str) -> Option<PathBuf> {
    let dir = root.join("plugins").join(name);
    for file in ["types.d.luau", "engine.d.luau"] {
        let path = dir.join(file);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn write(err_path: &Path, what: &str, body: &str) -> Result<(), EngineError> {
    if let Some(parent) = err_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| lsp_err(what, &e.to_string()))?;
    }
    std::fs::write(err_path, body).map_err(|e| {
        let _ = err_path;
        lsp_err(what, &e.to_string())
    })
}

fn lsp_err(what: &str, detail: &str) -> EngineError {
    EngineError::new(
        "E053",
        format!("Luau LSP/types sync failed ({what}): {detail}"),
        "check permissions in the project and rerun engine new or engine plugin add",
    )
}

fn merge_vscode(root: &Path, defs: &[String]) -> Result<(), EngineError> {
    let path = root.join(VSCODE);
    let mut value = if path.is_file() {
        let text = std::fs::read_to_string(&path)
            .map_err(|e| lsp_err("read .vscode/settings.json", &e.to_string()))?;
        serde_json::from_str(&text)
            .map_err(|e| lsp_err(".vscode/settings.json is not valid JSON", &e.to_string()))?
    } else {
        serde_json::json!({})
    };
    let object = value.as_object_mut().ok_or_else(|| {
        EngineError::new(
            "E053",
            ".vscode/settings.json must be a JSON object",
            "fix or remove .vscode/settings.json and rerun engine plugin add",
        )
    })?;
    object.insert(DEFINITIONS_KEY.into(), serde_json::json!(defs));
    let body = format!(
        "{}\n",
        serde_json::to_string_pretty(&value).unwrap_or_default()
    );
    write(&path, "write .vscode/settings.json", &body)
}

/// Generates `.luaurc`, `luau-lsp.json`, `.vscode/settings.json` merge,
/// `types/engine.d.luau` and active plugin type projections.
pub fn sync(root: &Path) -> Result<Vec<String>, EngineError> {
    let registry = SchemaRegistry::builtin();
    let config = EngineConfig::load(root)?;
    let mut written = Vec::new();
    let engine_types = root.join(ENGINE_TYPES);
    write(
        &engine_types,
        "write types/engine.d.luau",
        &schema::emit::d_luau(&registry),
    )?;
    written.push(ENGINE_TYPES.to_string());

    let plugin_dir = root.join(PLUGIN_TYPES_DIR);
    std::fs::create_dir_all(&plugin_dir)
        .map_err(|e| lsp_err("create types/plugins", &e.to_string()))?;
    let mut active = BTreeSet::new();
    for name in &config.plugins.enabled {
        let Some(source) = plugin_type_source(root, name) else {
            continue;
        };
        let rel = format!("{PLUGIN_TYPES_DIR}/{name}.d.luau");
        let body = std::fs::read_to_string(&source)
            .map_err(|e| lsp_err("read plugin types", &e.to_string()))?;
        write(&root.join(&rel), "write plugin types", &body)?;
        active.insert(format!("{name}.d.luau"));
        written.push(rel);
    }
    if let Ok(entries) = std::fs::read_dir(&plugin_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.path().is_file()
                && entry.path().extension().and_then(|e| e.to_str()) == Some("luau")
                && !active.contains(&name)
            {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    let luaurc_body = luaurc(&registry);
    write(&root.join(LUAURC), "write .luaurc", &luaurc_body)?;
    written.push(LUAURC.to_string());
    let config_body = lsp_config(root, &config, &registry);
    write(&root.join(LSP_CONFIG), "write luau-lsp.json", &config_body)?;
    written.push(LSP_CONFIG.to_string());
    let defs = definitions(root, &config);
    merge_vscode(root, &defs)?;
    written.push(VSCODE.to_string());
    Ok(written)
}

/// Verifies checked-in projections and runtime bindings against the single
/// schema source; missing optional files in old projects are tolerated.
pub fn check(root: &Path) -> Vec<EngineError> {
    let registry = SchemaRegistry::builtin();
    let mut errors = Vec::new();
    let path = root.join(ENGINE_TYPES);
    if path.is_file() {
        let expected = schema::emit::d_luau(&registry);
        match std::fs::read_to_string(&path) {
            Ok(actual) if actual == expected => {}
            Ok(_) => errors.push(projection_err(
                ENGINE_TYPES,
                "types/engine.d.luau is out of sync with the schema",
                "engine api --emit d.luau --out types/engine.d.luau",
            )),
            Err(e) => errors.push(projection_err(
                ENGINE_TYPES,
                &format!("could not read types/engine.d.luau: {e}"),
                "check file permissions",
            )),
        }
    }
    let config = EngineConfig::load(root).unwrap_or_default();
    let luaurc_path = root.join(LUAURC);
    if luaurc_path.is_file() {
        let expected = luaurc(&registry);
        match std::fs::read_to_string(&luaurc_path) {
            Ok(actual) if actual == expected => {}
            _ => errors.push(projection_err(
                LUAURC,
                ".luaurc is out of sync with the schema globals",
                "engine api --emit luaurc --out .luaurc",
            )),
        }
    }
    let lsp_path = root.join(LSP_CONFIG);
    if lsp_path.is_file() {
        let expected = lsp_config(root, &config, &registry);
        match std::fs::read_to_string(&lsp_path) {
            Ok(actual) if actual == expected => {}
            _ => errors.push(projection_err(
                LSP_CONFIG,
                "luau-lsp.json is out of sync with the schema or active plugins",
                "engine api --emit lsp --out luau-lsp.json",
            )),
        }
    }
    for name in &config.plugins.enabled {
        let Some(source) = plugin_type_source(root, name) else {
            continue;
        };
        let rel = format!("{PLUGIN_TYPES_DIR}/{name}.d.luau");
        let projected = root.join(&rel);
        let Ok(source_body) = std::fs::read_to_string(&source) else {
            errors.push(projection_err(
                &rel,
                &format!("could not read plugin types for {name}"),
                "check permissions under plugins/<name>/",
            ));
            continue;
        };
        match std::fs::read_to_string(&projected) {
            Ok(actual) if actual == source_body => {}
            Ok(_) => errors.push(projection_err(
                &rel,
                &format!("plugin type projection is out of sync with plugins/{name}"),
                "engine plugin add <name>",
            )),
            Err(_) => errors.push(projection_err(
                &rel,
                &format!("missing plugin type projection for {name}"),
                "engine plugin add <name>",
            )),
        }
    }
    errors
}

fn projection_err(file: &str, msg: &str, fix: &str) -> EngineError {
    EngineError::new("E053", msg.to_string(), fix.to_string()).at(file, 0)
}

/// Runtime binding registry vs schema declarations (R14 single source).
pub fn binding_errors(host: &script::ScriptHost) -> Vec<EngineError> {
    let registry = SchemaRegistry::builtin();
    registry
        .functions
        .iter()
        .filter(|f| !host.has_binding(f.module, f.name))
        .map(|f| {
            EngineError::new(
                "E053",
                format!(
                    "runtime binding missing for schema function {}",
                    f.qualified()
                ),
                format!(
                    "register {} in script bindings or fix the schema entry",
                    f.qualified()
                ),
            )
            .at("crates/schema/src/functions.rs", 0)
        })
        .collect()
}
