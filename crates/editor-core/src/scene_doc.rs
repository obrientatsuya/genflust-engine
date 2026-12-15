//! Minimal scene TOML editing model for Live View: parse the active scene,
//! expose entities/components/fields, apply validated drag/edit operations
//! and save atomically. Same `core::Scene` loader/validator as the runtime.
use std::path::{Path, PathBuf};

use api::EngineError;
use cli::EngineConfig;

pub const ADDABLE_COMPONENTS: &[&str] =
    &["transform", "sprite", "velocity", "collider", "controller"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneFieldView {
    pub name: String,
    pub value: String,
    pub numeric: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneComponentView {
    pub name: String,
    pub fields: Vec<SceneFieldView>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneEntityView {
    pub key: String,
    pub preset: Option<String>,
    pub tags: Vec<String>,
    pub components: Vec<SceneComponentView>,
}

#[derive(Debug, Clone)]
pub struct SceneDoc {
    path: PathBuf,
    rel: String,
    doc: toml::Value,
}

impl SceneDoc {
    /// Open the active scene declared in `engine.toml`; `None` for implicit
    /// main-only projects or when no scene file exists.
    pub fn open(root: &Path) -> Result<Option<Self>, EngineError> {
        let Ok(config) = EngineConfig::load(root) else {
            return Ok(None);
        };
        let Some(rel) = config.scene else {
            return Ok(None);
        };
        let path = root.join(&rel);
        if !path.is_file() {
            return Ok(None);
        }
        let text = std::fs::read_to_string(&path).map_err(|e| {
            scene_err(
                format!("could not read {rel}: {e}"),
                "check file permissions",
            )
        })?;
        let doc: toml::Value = toml::from_str(&text)
            .map_err(|e| scene_err(format!("invalid scene TOML {rel}: {e}"), "fix TOML syntax"))?;
        Ok(Some(Self {
            path,
            rel: rel.replace('\\', "/"),
            doc,
        }))
    }

    pub fn rel_path(&self) -> &str {
        &self.rel
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn scene_name(&self) -> String {
        self.doc
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("scene")
            .to_string()
    }

    pub fn entities(&self) -> Vec<SceneEntityView> {
        let mut out = Vec::new();
        let Some(list) = self.doc.get("entities").and_then(|v| v.as_array()) else {
            return out;
        };
        for entity in list {
            let key = entity
                .get("key")
                .and_then(|v| v.as_str())
                .unwrap_or("?")
                .to_string();
            let preset = entity
                .get("preset")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            let tags = entity
                .get("tags")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let mut components = Vec::new();
            let comps = entity.get("components").and_then(|v| v.as_table());
            if let Some(table) = comps {
                for name in ["transform", "sprite", "velocity", "collider", "props"] {
                    if let Some(value) = table.get(name) {
                        let fields = fields_of(value);
                        components.push(SceneComponentView {
                            name: name.to_string(),
                            fields,
                        });
                    }
                }
            }
            if let Some(controller) = entity.get("controller").and_then(|v| v.as_table()) {
                let fields = table_fields(controller);
                components.push(SceneComponentView {
                    name: "controller".into(),
                    fields,
                });
            }
            out.push(SceneEntityView {
                key,
                preset,
                tags,
                components,
            });
        }
        out
    }
}

#[path = "scene_doc_edit.rs"]
mod edit;

pub(super) fn scene_err(msg: impl Into<String>, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

pub(super) fn entity_mut<'a>(
    doc: &'a mut toml::Value,
    key: &str,
) -> Result<&'a mut toml::Value, EngineError> {
    doc.get_mut("entities")
        .and_then(|v| v.as_array_mut())
        .and_then(|list| {
            list.iter_mut()
                .find(|e| e.get("key").and_then(|k| k.as_str()) == Some(key))
        })
        .ok_or_else(|| scene_err(format!("entity not found: {key}"), "pick a scene entity"))
}

pub(super) fn components_mut(
    entity: &mut toml::Value,
) -> Result<&mut toml::map::Map<String, toml::Value>, EngineError> {
    let table = entity
        .as_table_mut()
        .ok_or_else(|| scene_err("entity is not a table", "fix scene TOML"))?;
    let comps = table
        .entry("components".to_string())
        .or_insert_with(|| toml::Value::Table(toml::map::Map::new()));
    comps
        .as_table_mut()
        .ok_or_else(|| scene_err("components is not a table", "fix scene TOML"))
}

fn fields_of(value: &toml::Value) -> Vec<SceneFieldView> {
    value.as_table().map(table_fields).unwrap_or_default()
}

fn table_fields(table: &toml::map::Map<String, toml::Value>) -> Vec<SceneFieldView> {
    table
        .iter()
        .filter(|(_, v)| !v.is_table() && !v.is_array())
        .map(|(name, value)| SceneFieldView {
            name: name.clone(),
            value: render(value),
            numeric: value.is_integer() || value.is_float(),
        })
        .collect()
}

pub(super) fn render(value: &toml::Value) -> String {
    match value {
        toml::Value::String(s) => s.clone(),
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(f) => {
            if f.fract() == 0.0 {
                format!("{f:.1}")
            } else {
                f.to_string()
            }
        }
        toml::Value::Boolean(b) => b.to_string(),
        other => other.to_string(),
    }
}

pub(super) fn parse_value(
    old: &Option<toml::Value>,
    raw: &str,
) -> Result<toml::Value, EngineError> {
    let raw = raw.trim();
    let invalid = || {
        scene_err(
            format!("invalid value: {raw}"),
            "use a number, true/false or text",
        )
    };
    match old {
        Some(toml::Value::Integer(_)) => raw
            .parse::<i64>()
            .map(toml::Value::Integer)
            .map_err(|_| invalid()),
        Some(toml::Value::Float(_)) => {
            let v = raw.parse::<f64>().map_err(|_| invalid())?;
            if !v.is_finite() {
                return Err(invalid());
            }
            Ok(toml::Value::Float(v))
        }
        Some(toml::Value::Boolean(_)) => raw
            .parse::<bool>()
            .map(toml::Value::Boolean)
            .map_err(|_| invalid()),
        Some(toml::Value::String(_)) => Ok(toml::Value::String(raw.to_string())),
        _ => {
            if let Ok(i) = raw.parse::<i64>() {
                Ok(toml::Value::Integer(i))
            } else if let Ok(f) = raw.parse::<f64>() {
                if f.is_finite() {
                    Ok(toml::Value::Float(f))
                } else {
                    Err(invalid())
                }
            } else if let Ok(b) = raw.parse::<bool>() {
                Ok(toml::Value::Boolean(b))
            } else {
                Ok(toml::Value::String(raw.to_string()))
            }
        }
    }
}
