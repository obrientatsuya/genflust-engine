//! `engine mcp [install <agente>]` (ENGINE_VISION2 §4.10): servidor MCP
//! JSON-RPC sobre stdio (wrapper fino do core) ou instalação determinística
//! de config/skill para claude-code, cursor e codex.

use std::path::Path;

use api::{EngineError, Formatter, Value};

use crate::mcp_backend::McpHost;

const GAME_AGENTS: &str = "# AGENTS.md — projeto de jogo\n\nEngine CLI-first: rode `engine cycle` antes de mudar código.\nContexto curto: `engine map`, `engine status`, `engine resume`; dúvida: `engine why`.\nDocs sob demanda: `engine docs <módulo>`, `engine examples <tema>`, `engine search \"intenção\"`.\nUse placeholders de arte por nome; nunca gere pixel art final.\n";

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    action: Option<&str>,
    arg: Option<&str>,
) -> Result<i32, EngineError> {
    match action {
        None => {
            let mut host = McpHost::new(root);
            let stdin = std::io::stdin();
            let stdout = std::io::stdout();
            mcp::serve(&mut host, stdin.lock(), stdout.lock())?;
            Ok(0)
        }
        Some("install") => {
            let agent = arg.ok_or_else(|| {
                EngineError::new(
                    "E144",
                    "mcp install exige um agente",
                    format!(
                        "use engine mcp install <{}>",
                        mcp::SUPPORTED_AGENTS.join("|")
                    ),
                )
            })?;
            install(root, fmt, agent)
        }
        Some(other) => Err(EngineError::new(
            "E144",
            format!("ação MCP inválida: {other}"),
            "use engine mcp (servidor) ou engine mcp install <agente>",
        )),
    }
}

fn install(root: &Path, fmt: &dyn Formatter, agent: &str) -> Result<i32, EngineError> {
    let files = mcp::install_files(agent)?;
    let mut written = Vec::new();
    for (rel, body) in files {
        let path = root.join(&rel);
        let content = if rel.ends_with("mcp.json") && path.is_file() {
            let existing = std::fs::read_to_string(&path).map_err(|e| {
                EngineError::new(
                    "E144",
                    format!("não consegui ler {rel}: {e}"),
                    "verifique permissões do arquivo MCP",
                )
            })?;
            mcp::merge_json_config(&existing)?
        } else {
            body
        };
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| {
                EngineError::new(
                    "E144",
                    format!("não consegui criar {}: {e}", parent.display()),
                    "verifique permissões do projeto",
                )
            })?;
        }
        std::fs::write(&path, content).map_err(|e| {
            EngineError::new(
                "E144",
                format!("não consegui gravar {rel}: {e}"),
                "verifique permissões do projeto",
            )
        })?;
        written.push(rel);
    }
    let agents_path = root.join("AGENTS.md");
    if !agents_path.is_file() {
        std::fs::write(&agents_path, GAME_AGENTS).map_err(|e| {
            EngineError::new(
                "E144",
                format!("não consegui gravar AGENTS.md: {e}"),
                "verifique permissões do projeto",
            )
        })?;
        written.push("AGENTS.md".into());
    }
    let table = Value::table(
        vec!["path".into()],
        written.iter().map(|rel| vec![Value::s(rel)]).collect(),
    );
    print!("{}", fmt.format("mcp", &table));
    println!("mcp: installed {agent}");
    Ok(0)
}
