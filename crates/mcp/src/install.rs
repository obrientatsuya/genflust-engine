//! `engine mcp install <agente>`: configuração determinística para
//! claude-code, cursor e codex (config MCP + skill/rules). Sem rede.

use api::EngineError;
use serde_json::{Value, json};

pub const SUPPORTED_AGENTS: &[&str] = &["claude-code", "cursor", "codex"];

const SKILL: &str = r#"# Genflust Engine (MCP)

Use as tools por workflow: `cycle` (check+run+testes), `observe` (state/ascii/screenshot/filmstrip), `why`, `eval`, `docs`, `snapshot`, `art_todo`.
Orçamento padrão 500 tokens por tool; respostas são TOON. `docs` detalha sintaxe e exemplos.
CLI equivalente: `engine check|cycle|run|test|state|screenshot|why|docs|examples|search|map|status|resume`.
"#;

const RULE: &str = r#"---
description: Genflust Engine workflow
alwaysApply: true
---
Rode `engine cycle` antes de concluir mudanças; use `engine map/status/resume` para contexto curto e `engine docs/examples` sob demanda. Nunca gere arte final: use placeholders por nome.
"#;

/// Arquivos (caminho relativo, conteúdo) para instalar o MCP no agente.
pub fn install_files(agent: &str) -> Result<Vec<(String, String)>, EngineError> {
    let config_json = |path_arg: &str| {
        let value = json!({
            "mcpServers": {
                "genflust": {
                    "command": "engine",
                    "args": ["mcp"],
                    "env": {}
                }
            }
        });
        let _ = path_arg;
        format!(
            "{}\n",
            serde_json::to_string_pretty(&value).unwrap_or_default()
        )
    };
    match agent {
        "claude-code" | "claude" => Ok(vec![
            (".mcp.json".into(), config_json(".mcp.json")),
            (".claude/skills/genflust/SKILL.md".into(), SKILL.into()),
        ]),
        "cursor" => Ok(vec![
            (".cursor/mcp.json".into(), config_json(".cursor/mcp.json")),
            (".cursor/rules/genflust.mdc".into(), RULE.into()),
        ]),
        "codex" => {
            let toml = "[mcp_servers.genflust]\ncommand = \"engine\"\nargs = [\"mcp\"]\nenv = {}\n";
            Ok(vec![
                (".codex/config.toml".into(), toml.into()),
                (".codex/rules/genflust.md".into(), SKILL.into()),
            ])
        }
        other => Err(EngineError::new(
            "E144",
            format!("agente MCP desconhecido: {other}"),
            format!("use um de: {}", SUPPORTED_AGENTS.join(", ")),
        )),
    }
}

/// Mescla o servidor `genflust` num `.mcp.json` existente preservando outros.
pub fn merge_json_config(existing: &str) -> Result<String, EngineError> {
    let mut value: Value = serde_json::from_str(existing).map_err(|e| {
        EngineError::new(
            "E144",
            format!("config MCP inválida: {e}"),
            "corrija o JSON existente ou remova o arquivo antes de instalar",
        )
    })?;
    let object = value.as_object_mut().ok_or_else(|| {
        EngineError::new(
            "E144",
            "config MCP precisa ser um objeto JSON",
            "corrija o arquivo existente",
        )
    })?;
    let servers = object.entry("mcpServers").or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or_else(|| {
        EngineError::new(
            "E144",
            "mcpServers precisa ser um objeto",
            "corrija o arquivo existente",
        )
    })?;
    servers.insert(
        "genflust".into(),
        json!({"command": "engine", "args": ["mcp"], "env": {}}),
    );
    Ok(format!(
        "{}\n",
        serde_json::to_string_pretty(&value).unwrap_or_default()
    ))
}
