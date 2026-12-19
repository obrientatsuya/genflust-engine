//! MCP resources: versioned canonical URIs + legacy aliases. Version/caps
//! come from the active session so clients discover only available surfaces.
use serde_json::{Value, json};

use crate::McpSessionInfo;

pub fn resources_json(plugin_resources: &[(String, String, String)]) -> Value {
    resources_json_for(plugin_resources, &McpSessionInfo::default())
}

pub fn resources_json_for(
    plugin_resources: &[(String, String, String)],
    session: &McpSessionInfo,
) -> Value {
    let caps = if session.capabilities.is_empty() {
        "none".to_string()
    } else {
        session.capabilities.join(",")
    };
    let query = format!("version={}&caps={}", session.version, caps);
    let mut list = Vec::new();
    for (base, name, desc) in [
        (
            "engine://llms.txt",
            "llms.txt",
            "L0 da API do projeto (<=3k tokens)",
        ),
        (
            "engine://AGENTS.md",
            "AGENTS.md",
            "regras e loop do projeto",
        ),
        (
            "engine://api",
            "api",
            "contrato publico gerado do schema Rust",
        ),
    ] {
        let uri = format!("{base}?{query}");
        list.push(json!({
            "uri": uri,
            "name": name,
            "description": desc,
            "mimeType": "text/plain",
            "version": session.version,
            "apiVersion": session.api_version,
            "capabilities": caps,
        }));
        // Legacy alias kept so older clients/tests keep resolving.
        list.push(json!({
            "uri": base,
            "name": name,
            "description": desc,
            "mimeType": "text/plain",
            "aliasOf": format!("{base}?{query}"),
        }));
    }
    for (uri, name, mime) in plugin_resources {
        let plugin_version = session
            .plugins
            .iter()
            .find(|(plugin, _)| plugin == name)
            .map(|(_, version)| version.clone());
        list.push(json!({
            "uri": uri,
            "name": name,
            "description": "L0 de plugin ativo",
            "mimeType": mime,
            "version": plugin_version.clone(),
            "capabilities": caps,
        }));
        if let Some(version) = plugin_version {
            list.push(json!({
                "uri": format!("{uri}?version={version}&engine={}", session.version),
                "name": format!("{name}@{}", version),
                "description": "L0 de plugin ativo (URI versionada)",
                "mimeType": mime,
                "version": version,
                "capabilities": caps,
            }));
        }
    }
    Value::Array(list)
}
