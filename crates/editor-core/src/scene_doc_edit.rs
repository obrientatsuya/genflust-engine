//! Validated scene edits (components and attribute values) for Live View.
use api::EngineError;

use crate::save::write_atomic;

use super::{
    ADDABLE_COMPONENTS, SceneDoc, components_mut, entity_mut, parse_value, render, scene_err,
};

impl SceneDoc {
    /// Add a component with safe defaults; validates through `core::Scene`.
    pub fn add_component(&mut self, key: &str, comp: &str) -> Result<String, EngineError> {
        if !ADDABLE_COMPONENTS.contains(&comp) {
            return Err(scene_err(
                format!("component not addable here: {comp}"),
                "use transform, sprite, velocity, collider or controller",
            ));
        }
        let before = self.doc.clone();
        let result = (|| {
            let entity = entity_mut(&mut self.doc, key)?;
            if comp == "controller" {
                let table = entity
                    .as_table_mut()
                    .ok_or_else(|| scene_err("entity is not a table", "fix scene TOML"))?;
                if table.contains_key("controller") {
                    return Err(scene_err(
                        format!("{key} already has controller"),
                        "edit the existing controller module",
                    ));
                }
                let mut ctrl = toml::map::Map::new();
                ctrl.insert("module".into(), toml::Value::String(key.to_string()));
                table.insert("controller".into(), toml::Value::Table(ctrl));
                return Ok(());
            }
            let comps = components_mut(entity)?;
            if comps.contains_key(comp) {
                return Err(scene_err(
                    format!("{key} already has {comp}"),
                    "drop onto another entity or edit the existing component",
                ));
            }
            let mut table = toml::map::Map::new();
            match comp {
                "transform" => {
                    table.insert("x".into(), toml::Value::Integer(0));
                    table.insert("y".into(), toml::Value::Integer(0));
                }
                "sprite" => {
                    table.insert("asset".into(), toml::Value::String(key.to_string()));
                }
                "velocity" => {
                    table.insert("vx".into(), toml::Value::Float(0.0));
                    table.insert("vy".into(), toml::Value::Float(0.0));
                }
                "collider" => {
                    table.insert("w".into(), toml::Value::Integer(8));
                    table.insert("h".into(), toml::Value::Integer(8));
                    table.insert("solid".into(), toml::Value::Boolean(false));
                }
                _ => {}
            }
            comps.insert(comp.to_string(), toml::Value::Table(table));
            Ok(())
        })();
        if let Err(err) = result {
            self.doc = before;
            return Err(err);
        }
        if let Err(err) = self.validate() {
            self.doc = before;
            return Err(err);
        }
        Ok(format!("added {comp} to {key}"))
    }

    /// Update one field of a component; parses according to the existing type.
    pub fn set_field(
        &mut self,
        key: &str,
        comp: &str,
        field: &str,
        raw: &str,
    ) -> Result<String, EngineError> {
        let before = self.doc.clone();
        let result = (|| {
            let entity = entity_mut(&mut self.doc, key)?;
            if comp == "controller" {
                let table = entity
                    .get_mut("controller")
                    .and_then(|v| v.as_table_mut())
                    .ok_or_else(|| {
                        scene_err(format!("{key} has no controller"), "add controller first")
                    })?;
                let old = table.get(field).cloned();
                let value = parse_value(&old, raw)?;
                table.insert(field.to_string(), value.clone());
                return Ok(format!("{key}.controller.{field} = {}", render(&value)));
            }
            let comps = components_mut(entity)?;
            let table = comps
                .get_mut(comp)
                .and_then(|v| v.as_table_mut())
                .ok_or_else(|| {
                    scene_err(
                        format!("{key} has no {comp} component"),
                        "add the component first",
                    )
                })?;
            let old = table.get(field).cloned();
            let value = parse_value(&old, raw)?;
            table.insert(field.to_string(), value.clone());
            Ok(format!("{key}.{comp}.{field} = {}", render(&value)))
        })()?;
        if let Err(err) = self.validate() {
            self.doc = before;
            return Err(err);
        }
        Ok(result)
    }

    /// Validate and write the scene atomically.
    pub fn save(&mut self) -> Result<(), EngineError> {
        self.validate()?;
        let text = toml::to_string(&self.doc)
            .map_err(|e| scene_err(format!("could not serialize scene: {e}"), "fix TOML values"))?;
        write_atomic(&self.path, text.as_bytes())
    }

    fn validate(&self) -> Result<(), EngineError> {
        let text = toml::to_string(&self.doc)
            .map_err(|e| scene_err(format!("could not serialize scene: {e}"), "fix TOML values"))?;
        let mut scene: core::Scene = toml::from_str(&text).map_err(|e| {
            scene_err(
                format!("scene validation failed: {e}"),
                "fix entity or component fields",
            )
        })?;
        scene.resolve_presets()?;
        scene.validate()
    }
}
