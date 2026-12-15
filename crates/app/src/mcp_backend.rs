//! Backend da tool MCP: implementa o mesmo core do CLI (Project/Session,
//! state, why, docs, check/test) sem subprocesso e sem misturar stdout do
//! servidor JSON-RPC. O `mcp` crate só conhece o protocolo e o formato.

use std::path::{Path, PathBuf};

use api::{EngineError, Formatter, Value};
use core::DEFAULT_SEED;
use mcp::{McpBackend, PluginTool};
use serde_json::Value as Json;

use crate::budget::BudgetFormatter;

pub struct McpHost {
    pub(super) root: PathBuf,
    pub(super) seed: u64,
    pub(super) session: Option<crate::Session>,
}

impl McpHost {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            seed: DEFAULT_SEED,
            session: None,
        }
    }

    pub(super) fn session(&mut self) -> Result<&mut crate::Session, EngineError> {
        if self.session.is_none() {
            self.session = Some(crate::Session::open(&self.root, self.seed)?);
        }
        Ok(self.session.as_mut().expect("session aberta"))
    }

    pub(super) fn format_value(
        &self,
        title: &str,
        value: &Value,
        budget: usize,
        full: bool,
    ) -> String {
        let inner = cli::formatter("toon");
        let fmt = BudgetFormatter::new(inner, budget.max(1), full, 1);
        fmt.format(title, value)
    }
}

fn call_args(args: &Json) -> (usize, bool) {
    let budget = args
        .get("budget")
        .and_then(Json::as_u64)
        .unwrap_or(500)
        .max(1) as usize;
    let full = args.get("full").and_then(Json::as_bool).unwrap_or(false);
    (budget, full)
}

impl McpBackend for McpHost {
    fn call_tool(&mut self, name: &str, args: &Json) -> Result<String, EngineError> {
        let (budget, full) = call_args(args);
        match name {
            "cycle" => self.tool_cycle(args, budget, full),
            "observe" => self.tool_observe(args, budget, full),
            "why" => self.tool_why(args, budget, full),
            "eval" => self.tool_eval(args, budget, full),
            "docs" => self.tool_docs(args, budget, full),
            "snapshot" => self.tool_snapshot(args, budget, full),
            "art_todo" => self.tool_art_todo(budget, full),
            other => {
                if let Some(output) = self.tool_plugin(other, args, budget, full)? {
                    Ok(output)
                } else {
                    Err(EngineError::new(
                        "E144",
                        format!("tool MCP desconhecida: {other}"),
                        "use tools/list para ver as tools ativas",
                    ))
                }
            }
        }
    }

    fn read_resource(&mut self, uri: &str) -> Result<String, EngineError> {
        let read = |rel: &str| -> Result<String, EngineError> {
            std::fs::read_to_string(self.root.join(rel)).map_err(|e| {
                EngineError::new(
                    "E144",
                    format!("recurso {uri} ausente ({rel}): {e}"),
                    "gere o arquivo (engine new/docs) ou remova o recurso",
                )
            })
        };
        match uri {
            "engine://llms.txt" => read("llms.txt"),
            "engine://AGENTS.md" => read("AGENTS.md"),
            "engine://api" => {
                let inner = cli::formatter("toon");
                Ok(inner.format("api", &crate::docs_cmd::api_value()))
            }
            _ => {
                let Some(rest) = uri.strip_prefix("plugin://") else {
                    return Err(EngineError::new(
                        "E144",
                        format!("recurso desconhecido: {uri}"),
                        "use resources/list para ver os recursos",
                    ));
                };
                let name = rest.split('/').next().unwrap_or("");
                let active = cli::EngineConfig::load(&self.root)?
                    .plugins
                    .enabled
                    .iter()
                    .any(|n| n == name);
                if !active {
                    return Err(EngineError::new(
                        "E144",
                        format!("recurso de plugin inativo: {uri}"),
                        "ative o plugin com engine plugin add <nome>",
                    ));
                }
                let installed = crate::plugins::scan_manifests(&self.root)?;
                let Some((dir, manifest)) = installed.get(name) else {
                    return Err(EngineError::new(
                        "E144",
                        format!("plugin não instalado: {name}"),
                        "use engine plugin list",
                    ));
                };
                let l0 = manifest.l0.clone().ok_or_else(|| {
                    EngineError::new(
                        "E144",
                        format!("plugin {name} não declara l0"),
                        "adicione l0 = \"llms.txt\" no plugin.toml",
                    )
                })?;
                std::fs::read_to_string(dir.join(l0)).map_err(|e| {
                    EngineError::new(
                        "E144",
                        format!("l0 do plugin {name}: {e}"),
                        "corrija o caminho l0 no manifest",
                    )
                })
            }
        }
    }

    fn plugin_tools(&self) -> Vec<PluginTool> {
        let Ok(config) = cli::EngineConfig::load(&self.root) else {
            return Vec::new();
        };
        let Ok(installed) = crate::plugins::scan_manifests(&self.root) else {
            return Vec::new();
        };
        let mut tools = Vec::new();
        for name in &config.plugins.enabled {
            let Some((dir, manifest)) = installed.get(name) else {
                continue;
            };
            if crate::plugins::validate_manifest(&self.root, dir, manifest).is_err() {
                continue;
            }
            for tool in &manifest.tools {
                tools.push(PluginTool {
                    name: tool.name.clone(),
                    description: tool.description.clone(),
                    category: tool.category.clone().unwrap_or_else(|| name.clone()),
                });
            }
        }
        tools
    }

    fn plugin_resources(&self) -> Vec<(String, String, String)> {
        let Ok(config) = cli::EngineConfig::load(&self.root) else {
            return Vec::new();
        };
        let Ok(installed) = crate::plugins::scan_manifests(&self.root) else {
            return Vec::new();
        };
        let mut resources = Vec::new();
        for name in &config.plugins.enabled {
            let Some((dir, manifest)) = installed.get(name) else {
                continue;
            };
            if manifest.l0.is_none()
                || crate::plugins::validate_manifest(&self.root, dir, manifest).is_err()
            {
                continue;
            }
            resources.push((
                format!("plugin://{name}/l0"),
                name.clone(),
                "text/plain".into(),
            ));
        }
        resources
    }
}
