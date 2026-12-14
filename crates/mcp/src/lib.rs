//! Servidor MCP MVP (ENGINE_VISION2 §4.10): wrapper fino do core do CLI em
//! JSON-RPC 2.0 sobre stdio. Tools são workflows (≤8), resources incluem
//! llms.txt/AGENTS/api/plugins ativos e prompts são receitas. O `app` injeta
//! um backend com o mesmo core; este crate não conhece o jogo nem o disco.

mod install;
mod protocol;
mod tools;

pub use install::{SUPPORTED_AGENTS, install_files, merge_json_config};
pub use protocol::serve;
pub use tools::{
    BUILTIN_TOOLS, MAX_TOOLS, PROTOCOL_VERSION, PluginTool, prompt_text, prompts_json,
    resources_json, tools_json, validate_tool_descriptions,
};

use api::EngineError;
use serde_json::Value;

/// Fronteira do wrapper MCP com o core do CLI (implementada no `app`).
pub trait McpBackend {
    fn call_tool(&mut self, name: &str, args: &Value) -> Result<String, EngineError>;
    fn read_resource(&mut self, uri: &str) -> Result<String, EngineError>;
    fn plugin_tools(&self) -> Vec<PluginTool> {
        Vec::new()
    }
    fn plugin_resources(&self) -> Vec<(String, String, String)> {
        Vec::new()
    }
}

/// Processa uma mensagem JSON-RPC; devolve None para notificações.
pub fn handle_message(raw: &str, backend: &mut dyn McpBackend) -> Option<String> {
    protocol::handle_message(raw, backend)
}
