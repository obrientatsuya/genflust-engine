//! MCP tool catalog (ENGINE_VISION2 4.10): <=8 workflow tools, 1-line
//! descriptions (<100 chars), budget per call, complete annotations
//! (readOnly/destructive/idempotent/openWorld) and plugin tools grouped by
//! category only while the plugin is active.
use serde_json::{Value, json};

pub const PROTOCOL_VERSION: &str = "2024-11-05";
pub const MAX_TOOLS: usize = 8;

#[derive(Debug, Clone)]
pub struct PluginTool {
    pub name: String,
    pub description: String,
    pub category: String,
}

pub const BUILTIN_TOOLS: &[&str] = &[
    "cycle", "observe", "why", "eval", "docs", "snapshot", "art_todo",
];

fn budget_prop() -> Value {
    json!({"type": "integer", "minimum": 1, "description": "orcamento em tokens"})
}

fn annotations(read_only: bool, destructive: bool, idempotent: bool) -> Value {
    json!({
        "readOnlyHint": read_only,
        "destructiveHint": destructive,
        "idempotentHint": idempotent,
        "openWorldHint": false
    })
}

pub fn tools_json(plugin_tools: &[PluginTool]) -> Value {
    let mut list = vec![
        json!({
            "name": "cycle",
            "description": "check + run + expectativas em 1 chamada",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frames": {"type": "integer", "minimum": 1},
                    "expect": {"type": ["string", "array"]},
                    "steps": {
                        "type": "array",
                        "description": "workflow tipado no servidor: [{op, ...}]",
                        "items": {"type": "object"}
                    },
                    "cancel": {"type": "boolean"},
                    "continue_on_error": {"type": "boolean"},
                    "budget": budget_prop(),
                    "page": {"type": "integer", "minimum": 1},
                    "cursor": {"type": "integer", "minimum": 1},
                    "client": {"type": "string"}
                }
            },
            "annotations": annotations(false, false, false)
        }),
        json!({
            "name": "observe",
            "description": "observa o jogo: state, ascii, screenshot ou filmstrip",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "view": {"type": "string", "enum": ["state", "ascii", "screenshot", "filmstrip"]},
                    "frames": {"type": ["integer", "array", "string"], "minimum": 0},
                    "filter": {"type": "string"},
                    "since": {"type": "string", "enum": ["last"]},
                    "full": {"type": "boolean"},
                    "page": {"type": "integer", "minimum": 1},
                    "cursor": {"type": "integer", "minimum": 1},
                    "client": {"type": "string"},
                    "budget": budget_prop()
                }
            },
            "annotations": annotations(true, false, true)
        }),
        json!({
            "name": "why",
            "description": "diagnostica invisivel, sem movimento, mensagem, evento, relacao, som",
            "inputSchema": {
                "type": "object",
                "required": ["question"],
                "properties": {
                    "question": {"type": "string"},
                    "frames": {"type": "integer", "minimum": 1},
                    "client": {"type": "string"},
                    "budget": budget_prop()
                }
            },
            "annotations": annotations(true, false, true)
        }),
        json!({
            "name": "eval",
            "description": "executa Luau em sandbox no estado atual (rollback em erro)",
            "inputSchema": {
                "type": "object",
                "required": ["code"],
                "properties": {
                    "code": {"type": "string", "maxLength": 16384},
                    "frames": {"type": "integer", "minimum": 0, "maximum": 3600},
                    "client": {"type": "string"},
                    "budget": budget_prop()
                }
            },
            "annotations": annotations(false, true, false)
        }),
        json!({
            "name": "docs",
            "description": "docs L1/L2, exemplos executaveis, busca por intencao ou api",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mode": {"type": "string", "enum": ["docs", "examples", "search", "api"]},
                    "topic": {"type": "string"},
                    "client": {"type": "string"},
                    "budget": budget_prop()
                }
            },
            "annotations": annotations(true, false, true)
        }),
        json!({
            "name": "snapshot",
            "description": "salva ou restaura snapshot deterministico",
            "inputSchema": {
                "type": "object",
                "required": ["action", "path"],
                "properties": {
                    "action": {"type": "string", "enum": ["save", "restore"]},
                    "path": {"type": "string"},
                    "frames": {"type": "integer", "minimum": 1},
                    "client": {"type": "string"},
                    "budget": budget_prop()
                }
            },
            "annotations": annotations(false, true, false)
        }),
        json!({
            "name": "art_todo",
            "description": "lista arte pendente em ART_TODO.md e sprites faltando",
            "inputSchema": {
                "type": "object",
                "properties": {"client": {"type": "string"}, "budget": budget_prop()}
            },
            "annotations": annotations(true, false, true)
        }),
    ];
    for tool in plugin_tools
        .iter()
        .take(MAX_TOOLS.saturating_sub(BUILTIN_TOOLS.len()))
    {
        let mut ann = annotations(false, true, false);
        if let Some(obj) = ann.as_object_mut() {
            obj.insert("category".into(), json!(tool.category));
        }
        list.push(json!({
            "name": tool.name,
            "description": tool.description,
            "inputSchema": {
                "type": "object",
                "properties": {"budget": budget_prop(), "args": {}},
                "additionalProperties": true
            },
            "annotations": ann
        }));
    }
    Value::Array(list)
}

pub fn validate_tool_descriptions(plugin_tools: &[PluginTool]) -> bool {
    let tools = tools_json(plugin_tools);
    let Some(list) = tools.as_array() else {
        return false;
    };
    list.len() <= MAX_TOOLS
        && list.iter().all(|tool| {
            tool.get("description")
                .and_then(Value::as_str)
                .is_some_and(|d| !d.is_empty() && d.chars().count() < 100)
                && tool
                    .get("annotations")
                    .and_then(Value::as_object)
                    .is_some_and(|a| {
                        [
                            "readOnlyHint",
                            "destructiveHint",
                            "idempotentHint",
                            "openWorldHint",
                        ]
                        .iter()
                        .all(|key| a.get(*key).is_some_and(Value::is_boolean))
                    })
        })
}

/// Group active plugin tools by category (used by tools/list metadata and
/// discovery docs) so removing a plugin immediately drops its group.
pub fn plugin_tools_by_category(plugin_tools: &[PluginTool]) -> Value {
    let mut categories: std::collections::BTreeMap<&str, Vec<Value>> =
        std::collections::BTreeMap::new();
    for tool in plugin_tools {
        categories
            .entry(tool.category.as_str())
            .or_default()
            .push(json!({
                "name": tool.name,
                "description": tool.description,
            }));
    }
    let mut out = serde_json::Map::new();
    for (category, tools) in categories {
        out.insert(category.to_string(), Value::Array(tools));
    }
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annotations_are_complete_and_eval_snapshot_are_destructive() {
        let tools = tools_json(&[]);
        let list = tools.as_array().unwrap();
        let eval = list.iter().find(|t| t["name"] == "eval").unwrap();
        assert_eq!(eval["annotations"]["readOnlyHint"], false);
        assert_eq!(eval["annotations"]["destructiveHint"], true);
        let snap = list.iter().find(|t| t["name"] == "snapshot").unwrap();
        assert_eq!(snap["annotations"]["readOnlyHint"], false);
        assert_eq!(snap["annotations"]["destructiveHint"], true);
        let observe = list.iter().find(|t| t["name"] == "observe").unwrap();
        assert_eq!(observe["annotations"]["readOnlyHint"], true);
        assert_eq!(observe["annotations"]["destructiveHint"], false);
        assert!(validate_tool_descriptions(&[]));
    }
}
