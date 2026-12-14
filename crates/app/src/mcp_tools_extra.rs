//! Tools MCP extras (docs/snapshot/art_todo/plugin tool) — mesmo core do CLI.

use api::{EngineError, Value};
use serde_json::Value as Json;

use super::mcp_backend::McpHost;
use super::mcp_tools_util::safe_rel;
use crate::Project;

impl McpHost {
    pub(super) fn tool_docs(
        &mut self,
        args: &Json,
        budget: usize,
        full: bool,
    ) -> Result<String, EngineError> {
        let mode = args.get("mode").and_then(Json::as_str).unwrap_or("docs");
        let topic = args.get("topic").and_then(Json::as_str).unwrap_or("");
        let value = match mode {
            "docs" => crate::docs_cmd::docs_value_root(&self.root, topic)?,
            "examples" => crate::docs_cmd::examples_value(topic)?,
            "search" => crate::search_cmd::search_value(topic),
            "api" => crate::docs_cmd::api_value(),
            other => {
                return Err(EngineError::new(
                    "E144",
                    format!("modo de docs invÃ¡lido: {other}"),
                    "use mode = docs|examples|search|api",
                ));
            }
        };
        let title = match mode {
            "examples" => {
                if topic.trim().is_empty() {
                    "examples"
                } else {
                    "example"
                }
            }
            "search" => "results",
            _ => mode,
        };
        Ok(self.format_value(title, &value, budget, full))
    }

    pub(super) fn tool_snapshot(
        &mut self,
        args: &Json,
        budget: usize,
        full: bool,
    ) -> Result<String, EngineError> {
        let action = args
            .get("action")
            .and_then(Json::as_str)
            .ok_or_else(|| EngineError::new("E144", "snapshot exige action", "use save|restore"))?;
        let rel = args
            .get("path")
            .and_then(Json::as_str)
            .ok_or_else(|| EngineError::new("E144", "snapshot exige path", "use out/snap.toml"))?;
        let path = safe_rel(rel)?;
        let full_path = self.root.join(&path);
        let frames = args.get("frames").and_then(Json::as_u64);
        let session = self.session()?;
        match action {
            "save" => {
                if let Some(n) = frames {
                    session.project.run_frames(n)?;
                }
                session.project.save_snapshot(&full_path)?;
                let value = Value::map(vec![
                    ("action".into(), Value::s("save")),
                    ("file".into(), Value::s(rel)),
                    ("frame".into(), Value::i(session.project.clock.frame as i64)),
                ]);
                Ok(self.format_value("snapshot", &value, budget, full))
            }
            "restore" => {
                session.project.restore_file(&full_path)?;
                if let Some(n) = frames {
                    session.project.run_frames(n)?;
                }
                let value = Value::map(vec![
                    ("action".into(), Value::s("restore")),
                    ("file".into(), Value::s(rel)),
                    ("frame".into(), Value::i(session.project.clock.frame as i64)),
                    (
                        "hash".into(),
                        Value::s(format!("{:016x}", session.project.frame_hash)),
                    ),
                ]);
                Ok(self.format_value("snapshot", &value, budget, full))
            }
            other => Err(EngineError::new(
                "E144",
                format!("aÃ§Ã£o de snapshot invÃ¡lida: {other}"),
                "use action = save|restore",
            )),
        }
    }

    pub(super) fn tool_art_todo(
        &mut self,
        budget: usize,
        full: bool,
    ) -> Result<String, EngineError> {
        let todo = std::fs::read_to_string(self.root.join("ART_TODO.md")).unwrap_or_default();
        let mut missing = Vec::new();
        if let Ok(project) = Project::build(&self.root, self.seed) {
            let world = project.world.lock().expect("poisoned");
            let registry = project.registry.lock().expect("poisoned");
            missing = crate::observe::missing_assets(&world, &registry);
            missing.sort();
            missing.dedup();
        }
        let table = Value::table(
            vec!["name".into()],
            missing
                .into_iter()
                .map(|name| vec![Value::s(name)])
                .collect(),
        );
        let value = Value::map(vec![
            ("todo".into(), Value::s(todo)),
            ("missing".into(), table),
        ]);
        Ok(self.format_value("art_todo", &value, budget, full))
    }

    pub(super) fn tool_plugin(
        &mut self,
        name: &str,
        args: &Json,
        budget: usize,
        full: bool,
    ) -> Result<Option<String>, EngineError> {
        let config = cli::EngineConfig::load(&self.root)?;
        let installed = crate::plugins::scan_manifests(&self.root)?;
        let mut selected: Option<std::path::PathBuf> = None;
        for plugin in &config.plugins.enabled {
            let Some((dir, manifest)) = installed.get(plugin) else {
                continue;
            };
            if crate::plugins::validate_manifest(&self.root, dir, manifest).is_err() {
                continue;
            }
            if let Some(tool) = manifest.tools.iter().find(|t| t.name == name) {
                let entry = tool.entry.as_deref().unwrap_or(&manifest.entry);
                selected = Some(dir.join(entry));
                break;
            }
        }
        let Some(entry) = selected else {
            return Ok(None);
        };
        let source = std::fs::read_to_string(&entry).map_err(|e| {
            EngineError::new(
                "E144",
                format!("nÃ£o consegui ler tool {}: {e}", entry.display()),
                "verifique [[tool]] entry no plugin.toml",
            )
        })?;
        let _ = args;
        let session = self.session()?;
        let value = session.project.eval(&source)?;
        let out = Value::map(vec![
            ("tool".into(), Value::s(name)),
            ("result".into(), value),
        ]);
        Ok(Some(self.format_value("plugin_tool", &out, budget, full)))
    }
}
