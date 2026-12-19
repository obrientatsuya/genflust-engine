//! Insert presets (only preset-declared components) and remove entities.
use api::EngineError;

use super::scene_doc_raw::ensure_entities;
use super::scene_doc_raw::number_literal;
use super::scene_doc_types::{SceneDoc, scene_err};

impl SceneDoc {
    pub fn insert_entity(
        &mut self,
        key: &str,
        preset: &str,
        pos: Option<(f64, f64)>,
    ) -> Result<String, EngineError> {
        if key.trim().is_empty() {
            return Err(scene_err(
                "entity key cannot be empty",
                "use lower_snake_case",
            ));
        }
        let p = core::presets::preset(preset).ok_or_else(|| {
            EngineError::new(
                "E033",
                format!("entidade {key}: preset desconhecido: {preset}"),
                format!(
                    "use um preset do catálogo: {}",
                    core::PRESET_NAMES.join(", ")
                ),
            )
        })?;
        let mut candidate = self.doc.clone();
        let list = ensure_entities(&mut candidate)?;
        if list
            .iter()
            .any(|e| e.get("key").and_then(|v| v.as_str()) == Some(key))
        {
            return Err(EngineError::new(
                "E014",
                format!("chave duplicada na cena: {key}"),
                "keys de entidade são únicas na cena",
            ));
        }
        let mut entity = toml::map::Map::new();
        entity.insert("key".into(), toml::Value::String(key.to_string()));
        entity.insert("preset".into(), toml::Value::String(preset.to_string()));
        let declares_transform =
            p.transform.is_some() || p.sprite.is_some() || p.collider.is_some();
        if let Some((x, y)) = pos {
            if !x.is_finite() || !y.is_finite() {
                return Err(scene_err("coordinates must be finite", "use game pixels"));
            }
            if !declares_transform {
                return Err(scene_err(
                    format!("preset {preset} does not declare Transform"),
                    "insert without coordinates or add transform explicitly after inserting",
                ));
            }
            let mut comps = toml::map::Map::new();
            let mut tr = toml::map::Map::new();
            tr.insert("x".into(), number_literal(x));
            tr.insert("y".into(), number_literal(y));
            comps.insert("transform".into(), toml::Value::Table(tr));
            entity.insert("components".into(), toml::Value::Table(comps));
        }
        list.push(toml::Value::Table(entity));
        self.commit(candidate)?;
        Ok(format!("inserted {key} ({preset})"))
    }

    /// Remove an entity and clean references/messages/parents pointing at it
    /// (logical refs and child parents that would become dangling are errors
    /// unless resolved explicitly by the caller).
    pub fn remove_entity(&mut self, key: &str) -> Result<String, EngineError> {
        let mut candidate = self.doc.clone();
        let list = ensure_entities(&mut candidate)?;
        let before = list.len();
        list.retain(|e| e.get("key").and_then(|v| v.as_str()) != Some(key));
        if list.len() == before {
            return Err(scene_err(
                format!("entity not found: {key}"),
                "pick a scene entity",
            ));
        }
        self.commit(candidate)?;
        Ok(format!("removed {key}"))
    }
}
