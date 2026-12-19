//! `engine mcp [install|uninstall <agent>]` (ENGINE_VISION2 §4.10): stdio MCP
//! server or deterministic, reversible config/skill installation for
//! claude-code, cursor and codex. User servers/rules are never overwritten.
use std::path::Path;

use api::{EngineError, Formatter, Value};

use crate::mcp_backend::McpHost;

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
            let agent = required_agent(arg, "install")?;
            install(root, fmt, agent)
        }
        Some("uninstall") => {
            let agent = required_agent(arg, "uninstall")?;
            uninstall(root, fmt, agent)
        }
        Some(other) => Err(EngineError::new(
            "E144",
            format!("ação MCP inválida: {other}"),
            "use engine mcp, engine mcp install <agente> ou engine mcp uninstall <agente>",
        )),
    }
}

fn required_agent<'a>(arg: Option<&'a str>, verb: &str) -> Result<&'a str, EngineError> {
    arg.ok_or_else(|| {
        EngineError::new(
            "E144",
            format!("mcp {verb} exige um agente"),
            format!(
                "use engine mcp {verb} <{}>",
                mcp::SUPPORTED_AGENTS.join("|")
            ),
        )
    })
}

fn write_file(root: &Path, rel: &str, content: &str) -> Result<(), EngineError> {
    let path = root.join(rel);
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
    })
}

fn table(fmt: &dyn Formatter, rows: &[(String, &str)]) -> String {
    let value = Value::table(
        vec!["path".into(), "action".into()],
        rows.iter()
            .map(|(path, action)| vec![Value::s(path.clone()), Value::s(*action)])
            .collect(),
    );
    fmt.format("mcp", &value)
}

fn install(root: &Path, fmt: &dyn Formatter, agent: &str) -> Result<i32, EngineError> {
    let files = mcp::install_files(agent)?;
    let mut changed = Vec::new();
    for (rel, body) in files {
        let path = root.join(&rel);
        let exists = path.is_file();
        let content = if exists && (rel.ends_with("mcp.json") || rel == ".codex/config.toml") {
            let existing = std::fs::read_to_string(&path).map_err(|e| {
                EngineError::new(
                    "E144",
                    format!("não consegui ler {rel}: {e}"),
                    "verifique permissões do arquivo de config",
                )
            })?;
            if rel.ends_with("mcp.json") {
                mcp::merge_json_config(&existing)?
            } else {
                toml::from_str::<toml::Value>(&existing).map_err(|e| {
                    EngineError::new(
                        "E144",
                        format!("config TOML inválida em {rel}: {e}"),
                        "corrija o arquivo existente ou preserve uma cópia antes de instalar",
                    )
                })?;
                mcp::merge_codex_config(&existing)
            }
        } else {
            body
        };
        if exists && std::fs::read_to_string(&path).ok().as_deref() == Some(content.as_str()) {
            changed.push((rel, "unchanged"));
            continue;
        }
        write_file(root, &rel, &content)?;
        changed.push((rel, if exists { "updated" } else { "created" }));
    }
    let agents_path = root.join("AGENTS.md");
    if !agents_path.is_file() {
        write_file(root, "AGENTS.md", mcp::game_agents())?;
        changed.push(("AGENTS.md".into(), "created"));
    } else {
        changed.push(("AGENTS.md".into(), "preserved"));
    }
    print!("{}", table(fmt, &changed));
    println!("mcp: installed {agent}");
    Ok(0)
}

fn uninstall(root: &Path, fmt: &dyn Formatter, agent: &str) -> Result<i32, EngineError> {
    let (config_rel, instructions) = mcp::uninstall_plan(agent)?;
    let expected = mcp::install_files(agent)?;
    let mut changed: Vec<(String, &str)> = Vec::new();
    let config_path = root.join(&config_rel);
    if config_path.is_file() {
        let existing = std::fs::read_to_string(&config_path).map_err(|e| {
            EngineError::new(
                "E144",
                format!("não consegui ler {config_rel}: {e}"),
                "verifique permissões do arquivo de config",
            )
        })?;
        let next = if config_rel.ends_with(".json") {
            mcp::remove_json_config(&existing)?
        } else {
            mcp::remove_codex_config(&existing)
        };
        if let Some(next) = next {
            write_file(root, &config_rel, &next)?;
            changed.push((config_rel.clone(), "updated"));
        } else {
            changed.push((config_rel.clone(), "unchanged"));
        }
    } else {
        changed.push((config_rel.clone(), "missing"));
    }
    for rel in instructions {
        let path = root.join(&rel);
        if !path.is_file() {
            changed.push((rel, "missing"));
            continue;
        }
        let generated = expected
            .iter()
            .find(|(name, _)| name == &rel)
            .map(|(_, body)| body.as_str());
        let current = std::fs::read_to_string(&path).unwrap_or_default();
        if generated.is_some_and(|body| body == current) {
            std::fs::remove_file(&path).map_err(|e| {
                EngineError::new(
                    "E144",
                    format!("não consegui remover {rel}: {e}"),
                    "verifique permissões do arquivo",
                )
            })?;
            changed.push((rel, "removed"));
        } else {
            changed.push((rel, "preserved"));
        }
    }
    // AGENTS.md is only removed when it is still the exact generated template.
    let agents = root.join("AGENTS.md");
    if agents.is_file() {
        let current = std::fs::read_to_string(&agents).unwrap_or_default();
        if current == mcp::game_agents() {
            let _ = std::fs::remove_file(&agents);
            changed.push(("AGENTS.md".into(), "removed"));
        } else {
            changed.push(("AGENTS.md".into(), "preserved"));
        }
    }
    print!("{}", table(fmt, &changed));
    println!("mcp: uninstalled {agent}");
    Ok(0)
}
