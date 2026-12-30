//! MCP server (docs/visao.md 4.10): thin wrapper around the CLI core over
//! JSON-RPC 2.0 stdio. Tools are workflows (<=8), resources are versioned and
//! scoped to active plugins, prompts are verifiable recipes; `app` injects
//! the backend with the same core and this crate never touches disk.

mod install;
mod prompts;
mod protocol;
mod resources;
mod tools;

pub use install::{
    SUPPORTED_AGENTS, game_agents, install_files, merge_codex_config, merge_json_config,
    remove_codex_config, remove_json_config, uninstall_plan,
};
pub use prompts::{prompt_text, prompts_json, validate_prompt_contract};
pub use protocol::{MAX_LINE_BYTES, serve};
pub use resources::{resources_json, resources_json_for};
pub use tools::{
    BUILTIN_TOOLS, MAX_TOOLS, PROTOCOL_VERSION, PluginTool, plugin_tools_by_category, tools_json,
    validate_tool_descriptions,
};

use api::EngineError;
use serde_json::Value;

/// Session identity surfaced by MCP resources/initialize (version + active
/// capabilities + plugin versions), so discovery reflects the live project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSessionInfo {
    pub version: String,
    pub api_version: String,
    pub capabilities: Vec<String>,
    pub plugins: Vec<(String, String)>,
}

impl Default for McpSessionInfo {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").into(),
            api_version: "0.1.0".into(),
            capabilities: Vec::new(),
            plugins: Vec::new(),
        }
    }
}

/// Boundary between the MCP wrapper and the CLI core (implemented in `app`).
/// Exactly 5 methods: tool call, resource read, plugin tools/resources and
/// session metadata.
pub trait McpBackend {
    fn call_tool(&mut self, name: &str, args: &Value) -> Result<String, EngineError>;
    fn read_resource(&mut self, uri: &str) -> Result<String, EngineError>;
    fn plugin_tools(&self) -> Vec<PluginTool> {
        Vec::new()
    }
    fn plugin_resources(&self) -> Vec<(String, String, String)> {
        Vec::new()
    }
    fn session_info(&self) -> McpSessionInfo {
        McpSessionInfo::default()
    }
}

/// Process one JSON-RPC message; returns None for notifications.
pub fn handle_message(raw: &str, backend: &mut dyn McpBackend) -> Option<String> {
    protocol::handle_message(raw, backend)
}
