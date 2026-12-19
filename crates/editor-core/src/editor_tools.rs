//! Editor tool registry: public `api::EditorTool` contracts with register/
//! unload lifecycle, fault containment (a failing tool is disabled with a
//! diagnostic, never breaking the host/project) and a small reference data
//! inspector built only on public SceneDoc APIs.
use api::{
    AssetSelection, EditorCommand, EditorContext, EditorPanel, EditorPanelRow, EditorTool,
    EngineError, Value,
};

use crate::SceneDoc;

#[derive(Default)]
pub struct EditorToolHost {
    tools: Vec<Box<dyn EditorTool>>,
    disabled: Vec<(String, String)>,
    diagnostics: Vec<String>,
}

impl EditorToolHost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, tool: Box<dyn EditorTool>) -> Result<(), EngineError> {
        let id = tool.id().to_string();
        if id.is_empty()
            || !id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        {
            return Err(EngineError::new(
                "E091",
                format!("invalid editor tool id: {id}"),
                "use lower_snake_case [a-z0-9_-]",
            ));
        }
        self.tools.retain(|t| t.id() != id);
        self.disabled.retain(|(name, _)| name != &id);
        self.tools.push(tool);
        Ok(())
    }

    /// Lifecycle unload: removes the tool and all commands/panels/assets it
    /// exposed. The project keeps working without it.
    pub fn unload(&mut self, id: &str) -> bool {
        let before = self.tools.len();
        self.tools.retain(|t| t.id() != id);
        before != self.tools.len()
    }

    pub fn tool_ids(&self) -> Vec<&str> {
        self.tools.iter().map(|t| t.id()).collect()
    }

    pub fn commands(&self) -> Vec<(String, EditorCommand)> {
        self.tools
            .iter()
            .flat_map(|t| {
                t.commands()
                    .into_iter()
                    .map(move |c| (t.id().to_string(), c))
            })
            .collect()
    }

    pub fn panel(&self, id: &str, context: &EditorContext) -> Option<EditorPanel> {
        self.tools
            .iter()
            .find(|t| t.id() == id)
            .map(|t| t.panel(context))
    }

    pub fn assets(&self, query: &str) -> Vec<AssetSelection> {
        let mut out: Vec<AssetSelection> =
            self.tools.iter().flat_map(|t| t.assets(query)).collect();
        out.sort_by(|a, b| a.name.cmp(&b.name).then(a.kind.cmp(&b.kind)));
        out.dedup();
        out
    }

    /// Run a tool command; a failure disables the faulty tool, records a
    /// structured diagnostic and preserves the rest of the host.
    pub fn run(&mut self, id: &str, command: &str, args: &Value) -> Result<Value, EngineError> {
        let Some(index) = self.tools.iter().position(|t| t.id() == id) else {
            return Err(EngineError::new(
                "E144",
                format!("editor tool unavailable: {id}"),
                "check disabled tools or register the tool again",
            ));
        };
        let result = self.tools[index].run(command, args);
        match result {
            Ok(value) => Ok(value),
            Err(err) => {
                self.tools.remove(index);
                let msg = format!("{}: {}", err.code, err.msg);
                self.diagnostics.push(format!(
                    "editor tool '{id}' disabled after failure in '{command}': {msg}"
                ));
                self.disabled.push((id.to_string(), msg));
                Err(err)
            }
        }
    }

    pub fn diagnostics(&self) -> &[String] {
        &self.diagnostics
    }

    pub fn disabled(&self) -> &[(String, String)] {
        &self.disabled
    }
}

/// Reference data-inspection tool used by the Bomberman flow: reads the active
/// scene through public `SceneDoc` APIs and exposes a panel/commands/assets.
pub struct SceneDataInspector {
    root: std::path::PathBuf,
}

impl SceneDataInspector {
    pub fn new(root: &std::path::Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }
}

impl EditorTool for SceneDataInspector {
    fn id(&self) -> &str {
        "scene_data"
    }

    fn commands(&self) -> Vec<EditorCommand> {
        vec![
            EditorCommand {
                id: "refresh".into(),
                label: "Refresh scene data".into(),
                shortcut: Some("F5".into()),
            },
            EditorCommand {
                id: "inspect_entity".into(),
                label: "Inspect entity".into(),
                shortcut: None,
            },
        ]
    }

    fn panel(&self, context: &EditorContext) -> EditorPanel {
        let doc = SceneDoc::open(&self.root).ok().flatten();
        let mut rows = Vec::new();
        match doc {
            Some(doc) => {
                let entities = doc.entities();
                rows.push(EditorPanelRow {
                    label: "scene".into(),
                    value: doc.rel_path().to_string(),
                    role: "ok",
                });
                rows.push(EditorPanelRow {
                    label: "entities".into(),
                    value: entities.len().to_string(),
                    role: "ok",
                });
                let messages: usize = entities.iter().map(|e| e.messages.len()).sum();
                let refs: usize = entities.iter().map(|e| e.references.len()).sum();
                rows.push(EditorPanelRow {
                    label: "references".into(),
                    value: refs.to_string(),
                    role: "ok",
                });
                rows.push(EditorPanelRow {
                    label: "messages".into(),
                    value: messages.to_string(),
                    role: "ok",
                });
                if let Some(selected) = context.selected_entity.as_deref()
                    && let Some(entity) = entities.iter().find(|e| e.key == selected)
                {
                    let comps: Vec<&str> =
                        entity.components.iter().map(|c| c.name.as_str()).collect();
                    rows.push(EditorPanelRow {
                        label: format!("selected.{selected}"),
                        value: comps.join(","),
                        role: "new",
                    });
                }
            }
            None => rows.push(EditorPanelRow {
                label: "scene".into(),
                value: "implicit main.luau".into(),
                role: "change",
            }),
        }
        EditorPanel {
            id: self.id().into(),
            title: "Game data".into(),
            rows,
        }
    }

    fn assets(&self, query: &str) -> Vec<AssetSelection> {
        let q = query.to_lowercase();
        let Some(doc) = SceneDoc::open(&self.root).ok().flatten() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for entity in doc.entities() {
            if let Some(sprite) = entity.components.iter().find(|c| c.name == "sprite")
                && let Some(asset) = sprite.fields.iter().find(|f| f.name == "asset")
                && (q.is_empty() || asset.value.to_lowercase().contains(&q))
            {
                out.push(AssetSelection {
                    name: asset.value.clone(),
                    kind: "sprite".into(),
                    source: entity.key.clone(),
                });
            }
        }
        out.sort_by(|a, b| a.name.cmp(&b.name).then(a.source.cmp(&b.source)));
        out.dedup();
        out
    }

    fn run(&mut self, command: &str, args: &Value) -> Result<Value, EngineError> {
        match command {
            "refresh" => Ok(Value::map(vec![(
                "scene".into(),
                Value::s(
                    SceneDoc::open(&self.root)
                        .ok()
                        .flatten()
                        .map(|d| d.rel_path().to_string())
                        .unwrap_or_default(),
                ),
            )])),
            "inspect_entity" => {
                let key = match args {
                    Value::Map(items) => {
                        items
                            .iter()
                            .find(|(k, _)| k == "entity")
                            .and_then(|(_, v)| match v {
                                Value::Str(s) => Some(s.clone()),
                                _ => None,
                            })
                    }
                    _ => None,
                }
                .ok_or_else(|| {
                    EngineError::new(
                        "E144",
                        "inspect_entity requires entity key",
                        "pass an entity key in args",
                    )
                })?;
                let doc = SceneDoc::open(&self.root).ok().flatten().ok_or_else(|| {
                    EngineError::new(
                        "E144",
                        "no active scene to inspect",
                        "open a project with scenes/<name>.toml",
                    )
                })?;
                let entity = doc.entity(&key).ok_or_else(|| {
                    EngineError::new(
                        "E144",
                        format!("entity not found: {key}"),
                        "pick an existing scene entity key",
                    )
                })?;
                Ok(Value::map(vec![
                    ("entity".into(), Value::s(key)),
                    (
                        "components".into(),
                        Value::s(
                            entity
                                .components
                                .iter()
                                .map(|c| c.name.clone())
                                .collect::<Vec<_>>()
                                .join(","),
                        ),
                    ),
                    ("preset".into(), Value::s(entity.preset.unwrap_or_default())),
                ]))
            }
            other => Err(EngineError::new(
                "E144",
                format!("unknown editor tool command: {other}"),
                "use refresh or inspect_entity",
            )),
        }
    }
}
