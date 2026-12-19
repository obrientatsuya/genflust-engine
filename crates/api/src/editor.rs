//! Editor extension contracts (ENGINE_VISION2 3.5/6.3): commands, panel rows
//! and asset selection exposed by data-driven tools without touching the core.
use crate::{EngineError, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorCommand {
    pub id: String,
    pub label: String,
    pub shortcut: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorPanelRow {
    pub label: String,
    pub value: String,
    pub role: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorPanel {
    pub id: String,
    pub title: String,
    pub rows: Vec<EditorPanelRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorContext {
    pub scene: String,
    pub selected_entity: Option<String>,
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSelection {
    pub name: String,
    pub kind: String,
    pub source: String,
}

/// Small extension contract (5 methods): commands, a data panel, asset
/// selection and command execution. Never receives world storage or handles;
/// `run` returns structured errors and the host contains failures by disabling
/// the faulty tool (same lifecycle as optional plugins).
pub trait EditorTool {
    fn id(&self) -> &str;
    fn commands(&self) -> Vec<EditorCommand>;
    fn panel(&self, context: &EditorContext) -> EditorPanel;
    fn assets(&self, query: &str) -> Vec<AssetSelection>;
    fn run(&mut self, command: &str, args: &Value) -> Result<Value, EngineError>;
}
