//! Catálogo MCP (ENGINE_VISION2 §4.10): ≤8 tools orientadas a workflow,
//! descrição de 1 linha (<100 chars), orçamento por chamada, annotations
//! readOnlyHint/destructiveHint. Recursos e prompts não gastam slot de tool.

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
    json!({"type": "integer", "minimum": 1, "description": "orçamento em tokens"})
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
                    "expect": {"type": "string"},
                    "budget": budget_prop()
                }
            },
            "annotations": {"readOnlyHint": false, "destructiveHint": false}
        }),
        json!({
            "name": "observe",
            "description": "observa o jogo: state, ascii, screenshot ou filmstrip",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "view": {"type": "string", "enum": ["state", "ascii", "screenshot", "filmstrip"]},
                    "frames": {"type": "integer", "minimum": 0},
                    "filter": {"type": "string"},
                    "full": {"type": "boolean"},
                    "budget": budget_prop()
                }
            },
            "annotations": {"readOnlyHint": true}
        }),
        json!({
            "name": "why",
            "description": "diagnostica invisível, sem movimento, mensagem, evento, relação, som",
            "inputSchema": {
                "type": "object",
                "required": ["question"],
                "properties": {
                    "question": {"type": "string"},
                    "frames": {"type": "integer", "minimum": 1},
                    "budget": budget_prop()
                }
            },
            "annotations": {"readOnlyHint": true}
        }),
        json!({
            "name": "eval",
            "description": "executa Luau em sandbox no estado atual (rollback em erro)",
            "inputSchema": {
                "type": "object",
                "required": ["code"],
                "properties": {
                    "code": {"type": "string"},
                    "frames": {"type": "integer", "minimum": 0},
                    "budget": budget_prop()
                }
            },
            "annotations": {"readOnlyHint": false}
        }),
        json!({
            "name": "docs",
            "description": "docs L1/L2, exemplos executáveis, busca por intenção ou api",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mode": {"type": "string", "enum": ["docs", "examples", "search", "api"]},
                    "topic": {"type": "string"},
                    "budget": budget_prop()
                }
            },
            "annotations": {"readOnlyHint": true}
        }),
        json!({
            "name": "snapshot",
            "description": "salva ou restaura snapshot determinístico",
            "inputSchema": {
                "type": "object",
                "required": ["action", "path"],
                "properties": {
                    "action": {"type": "string", "enum": ["save", "restore"]},
                    "path": {"type": "string"},
                    "frames": {"type": "integer", "minimum": 1},
                    "budget": budget_prop()
                }
            },
            "annotations": {"readOnlyHint": false, "destructiveHint": true}
        }),
        json!({
            "name": "art_todo",
            "description": "lista arte pendente em ART_TODO.md e sprites faltando",
            "inputSchema": {
                "type": "object",
                "properties": {"budget": budget_prop()}
            },
            "annotations": {"readOnlyHint": true}
        }),
    ];
    for tool in plugin_tools
        .iter()
        .take(MAX_TOOLS.saturating_sub(BUILTIN_TOOLS.len()))
    {
        list.push(json!({
            "name": tool.name,
            "description": tool.description,
            "inputSchema": {
                "type": "object",
                "properties": {"budget": budget_prop(), "args": {}},
                "additionalProperties": true
            },
            "annotations": {"readOnlyHint": false, "category": tool.category}
        }));
    }
    Value::Array(list)
}

pub fn resources_json(plugin_resources: &[(String, String, String)]) -> Value {
    let mut list = vec![
        json!({
            "uri": "engine://llms.txt",
            "name": "llms.txt",
            "description": "L0 da API do projeto (≤3k tokens)",
            "mimeType": "text/plain"
        }),
        json!({
            "uri": "engine://AGENTS.md",
            "name": "AGENTS.md",
            "description": "regras e loop do projeto",
            "mimeType": "text/plain"
        }),
        json!({
            "uri": "engine://api",
            "name": "api",
            "description": "contrato público gerado do schema Rust",
            "mimeType": "text/plain"
        }),
    ];
    for (uri, name, mime) in plugin_resources {
        list.push(json!({
            "uri": uri,
            "name": name,
            "description": "L0 de plugin ativo",
            "mimeType": mime
        }));
    }
    Value::Array(list)
}

pub fn prompts_json() -> Value {
    json!([
        {
            "name": "new-game",
            "description": "cria um jogo mínimo jogável e verifica com engine cycle",
            "arguments": [
                {"name": "name", "description": "nome do projeto", "required": true},
                {"name": "idea", "description": "mecânica principal", "required": false}
            ]
        },
        {
            "name": "fix-failing-test",
            "description": "diagnostica o teste que falha e corrige com o menor diff",
            "arguments": [
                {"name": "test", "description": "nome ou trecho da falha", "required": true}
            ]
        },
        {
            "name": "add-juice",
            "description": "adiciona feedback visual curto e verificável sem tocar na arte",
            "arguments": [
                {"name": "effect", "description": "efeito desejado", "required": true}
            ]
        }
    ])
}

pub fn prompt_text(name: &str, args: &Value) -> Option<String> {
    let arg = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let text = match name {
        "new-game" => format!(
            "Crie o projeto `{}` com `engine new {}` e implemente: {}. Rode `engine cycle` até `cycle: ok`; use placeholders de arte.",
            arg("name"),
            arg("name"),
            if arg("idea").is_empty() {
                "um jogo curto jogável".to_string()
            } else {
                arg("idea")
            }
        ),
        "fix-failing-test" => format!(
            "Rode `engine test` e foque em `{}`; use `engine why` para causas ranqueadas, faça o menor diff e confirme com `engine cycle`.",
            arg("test")
        ),
        "add-juice" => format!(
            "Adicione o efeito `{}` via metadados TOML/parâmetros, sem gerar pixel art; verifique com `engine filmstrip --frames 0,10,20,30` e `engine cycle`.",
            arg("effect")
        ),
        _ => return None,
    };
    Some(text)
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
        })
}
