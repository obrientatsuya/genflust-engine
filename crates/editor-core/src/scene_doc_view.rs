//! Schema-driven projections of a `SceneDoc`: outliner search, editor-only
//! markers and component choices derived from the single schema registry.
use schema::{Field, SchemaRegistry};

use super::scene_doc_types::{ComponentChoice, SceneDoc, SceneMarker};
use super::scene_doc_view_fields::{controller_module, entity_view, field_spec, transform_xy};

const COMPONENT_ORDER: &[&str] = &[
    "transform",
    "sprite",
    "velocity",
    "collider",
    "props",
    "controller",
];

impl SceneDoc {
    pub fn entities(&self) -> Vec<super::scene_doc_types::SceneEntityView> {
        let resolved = resolved_scene(&self.doc);
        let Some(list) = self.doc.get("entities").and_then(|v| v.as_array()) else {
            return Vec::new();
        };
        list.iter()
            .map(|raw| entity_view(raw, resolved.as_ref()))
            .collect()
    }

    pub fn entity(&self, key: &str) -> Option<super::scene_doc_types::SceneEntityView> {
        self.entities().into_iter().find(|e| e.key == key)
    }

    /// Case-insensitive outliner search over key, tags, preset and references.
    pub fn search_entities(&self, query: &str) -> Vec<super::scene_doc_types::SceneEntityView> {
        let q = query.trim().to_lowercase();
        self.entities()
            .into_iter()
            .filter(|e| {
                q.is_empty()
                    || e.key.to_lowercase().contains(&q)
                    || e.tags.iter().any(|t| t.to_lowercase().contains(&q))
                    || e.preset
                        .as_deref()
                        .is_some_and(|p| p.to_lowercase().contains(&q))
                    || e.references.values().any(|t| t.to_lowercase().contains(&q))
            })
            .collect()
    }

    /// Editor-only markers for entities without a sprite (spawn/logic/audio).
    /// They are never written to TOML and never enter the exported game.
    pub fn markers(&self) -> Vec<SceneMarker> {
        self.entities()
            .into_iter()
            .filter(|e| !e.has_sprite)
            .map(|e| {
                let audio = e.tags.iter().any(|t| t == "audio" || t == "speaker")
                    || e.preset.as_deref() == Some("speaker")
                    || controller_module(&e).is_some_and(|m| {
                        m.contains("speaker") || m.contains("audio") || m.contains("sound")
                    });
                let spawn = e.tags.iter().any(|t| t == "spawn")
                    || e.preset.as_deref() == Some("empty")
                    || e.key.contains("spawn");
                let kind = if audio {
                    "audio"
                } else if spawn {
                    "spawn"
                } else {
                    "logic"
                };
                let (x, y) = transform_xy(&e);
                SceneMarker {
                    key: e.key.clone(),
                    kind,
                    x,
                    y,
                }
            })
            .collect()
    }

    /// Component catalog for the inspector: schema fields/limits/defaults and
    /// dependency requirements before adding. Capabilities unavailable to the
    /// entity are explicit, never silently offered.
    pub fn component_choices(&self, key: &str) -> Vec<ComponentChoice> {
        let registry = SchemaRegistry::builtin();
        let entity = self.entity(key);
        let has = |comp: &str| {
            entity
                .as_ref()
                .is_some_and(|e| e.components.iter().any(|c| c.name == comp))
        };
        let mut choices = Vec::new();
        for comp in COMPONENT_ORDER {
            let Some(schema) = registry.component(comp) else {
                continue;
            };
            let requires: Vec<String> = schema.requires.iter().map(|s| s.to_string()).collect();
            let mut reason = None;
            if has(comp) {
                reason = Some(format!("already present on {key}"));
            } else {
                for dep in &requires {
                    if !has(dep) {
                        reason = Some(format!("requires {dep}; add {dep} first"));
                        break;
                    }
                }
            }
            choices.push(ComponentChoice {
                name: (*comp).into(),
                description: schema.description.into(),
                requires,
                available: reason.is_none(),
                reason,
                fields: schema.fields.iter().map(field_spec).collect(),
            });
        }
        choices
    }

    /// Preset catalog names (stable order) for the insert palette.
    /// Whether a preset declares Transform (positionable on insert).
    pub fn preset_declares_transform(preset: &str) -> bool {
        core::presets::preset(preset)
            .is_some_and(|p| p.transform.is_some() || p.sprite.is_some() || p.collider.is_some())
    }
    pub fn preset_names() -> &'static [&'static str] {
        core::PRESET_NAMES
    }

    /// Controller modules available in `controllers/*.luau` (sorted stems).
    pub fn controller_modules(&self) -> Vec<String> {
        let dir = self.root.join("controllers");
        let mut out = Vec::new();
        let Ok(read) = std::fs::read_dir(&dir) else {
            return out;
        };
        for entry in read.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("luau")
                && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            {
                out.push(stem.to_string());
            }
        }
        out.sort();
        out.dedup();
        out
    }

    pub fn schema_field(comp: &str, field: &str) -> Option<Field> {
        let registry = SchemaRegistry::builtin();
        registry
            .component(comp)
            .and_then(|c| c.fields.iter().find(|f| f.name == field))
            .cloned()
    }
}

pub(crate) fn resolved_scene(doc: &toml::Value) -> Option<core::Scene> {
    let text = super::scene_doc_types::render_doc(doc).ok()?;
    let mut scene: core::Scene = toml::from_str(&text).ok()?;
    scene.resolve_presets().ok()?;
    Some(scene)
}
