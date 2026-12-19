//! Scene document types: schema views, operations, diff entries and stable
//! serialization helpers shared by the scene editor modules.
use std::collections::BTreeMap;
use std::path::PathBuf;

use api::EngineError;
pub const ADDABLE_COMPONENTS: &[&str] = &[
    "transform",
    "sprite",
    "velocity",
    "collider",
    "controller",
    "props",
];
pub const LOGICAL_SLOTS: &[&str] = &["owner", "target", "equipped"];
pub const MAX_HISTORY: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldOrigin {
    Explicit,
    Preset,
    SchemaDefault,
}

impl FieldOrigin {
    pub fn label(self) -> &'static str {
        match self {
            Self::Explicit => "explicit",
            Self::Preset => "preset",
            Self::SchemaDefault => "default",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneFieldView {
    pub name: String,
    pub value: String,
    pub numeric: bool,
    pub kind: String,
    pub description: String,
    pub required: bool,
    pub default: Option<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub origin: FieldOrigin,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneComponentView {
    pub name: String,
    pub description: String,
    pub requires: Vec<String>,
    pub fields: Vec<SceneFieldView>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneMessageView {
    pub name: String,
    pub target: String,
    pub payload: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneEntityView {
    pub key: String,
    pub preset: Option<String>,
    pub tags: Vec<String>,
    pub components: Vec<SceneComponentView>,
    pub parent: Option<String>,
    pub socket: Option<String>,
    pub attach_align: bool,
    pub remove_policy: Option<String>,
    pub references: BTreeMap<String, String>,
    pub messages: Vec<SceneMessageView>,
    pub sockets: Vec<String>,
    pub has_sprite: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneMarker {
    pub key: String,
    pub kind: &'static str,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldSpecView {
    pub name: String,
    pub kind: String,
    pub required: bool,
    pub description: String,
    pub default: Option<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComponentChoice {
    pub name: String,
    pub description: String,
    pub requires: Vec<String>,
    pub available: bool,
    pub reason: Option<String>,
    pub fields: Vec<FieldSpecView>,
}

/// Concrete TOML value change (old -> new); used by batch preview/persist plans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneDiffEntry {
    pub entity: String,
    pub component: String,
    pub field: String,
    pub old: Option<String>,
    pub new: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SceneOp {
    SetField {
        key: String,
        comp: String,
        field: String,
        value: String,
    },
    AddComponent {
        key: String,
        comp: String,
    },
    RemoveComponent {
        key: String,
        comp: String,
    },
    InsertEntity {
        key: String,
        preset: String,
        x: Option<f64>,
        y: Option<f64>,
    },
    RemoveEntity {
        key: String,
    },
    SetTransform {
        key: String,
        x: f64,
        y: f64,
    },
    SetReference {
        key: String,
        slot: String,
        target: Option<String>,
    },
    SetParent {
        key: String,
        parent: Option<String>,
        socket: Option<String>,
        align: bool,
        policy: Option<String>,
    },
    AddMessage {
        key: String,
        name: String,
        target: String,
        payload: BTreeMap<String, toml::Value>,
    },
    RemoveMessage {
        key: String,
        index: usize,
    },
    SetController {
        key: String,
        module: Option<String>,
        events: Option<Vec<String>>,
        state: Option<BTreeMap<String, toml::Value>>,
    },
}

#[derive(Debug, Clone)]
pub struct SceneDoc {
    pub(crate) root: PathBuf,
    pub(crate) path: PathBuf,
    pub(crate) rel: String,
    pub(crate) doc: toml::Value,
    pub(crate) original_doc: toml::Value,
    pub(crate) original_text: String,
    pub(crate) disk_revision: String,
    pub(crate) undo: Vec<toml::Value>,
    pub(crate) redo: Vec<toml::Value>,
}

pub(crate) fn parse_doc(text: &str, rel: &str) -> Result<toml::Value, EngineError> {
    let doc: toml::Value = toml::from_str(text)
        .map_err(|e| scene_err(format!("invalid scene TOML {rel}: {e}"), "fix TOML syntax"))?;
    if !doc.is_table() {
        return Err(scene_err("scene root must be a table", "use schema = 1"));
    }
    Ok(doc)
}

pub(crate) fn render_doc(doc: &toml::Value) -> Result<String, EngineError> {
    toml::to_string(doc)
        .map_err(|e| scene_err(format!("could not serialize scene: {e}"), "fix TOML values"))
}

pub(crate) fn revision_of_text(text: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

pub(crate) fn scene_err(msg: impl Into<String>, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

pub(crate) fn normalize_rel(rel: &str) -> Result<String, EngineError> {
    let p = std::path::Path::new(rel);
    if rel.is_empty()
        || p.is_absolute()
        || p.components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        || p.extension().and_then(|e| e.to_str()) != Some("toml")
    {
        return Err(scene_err(
            format!("invalid scene path: {rel}"),
            "use a project-relative scenes/<name>.toml path",
        ));
    }
    Ok(rel.replace('\\', "/"))
}
