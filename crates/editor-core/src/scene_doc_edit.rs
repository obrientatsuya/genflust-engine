//! Validated scene edits: schema fields, component add/remove with dependency
//! resolution and transform moves. Operations work on a candidate clone and
//! commit atomically with undo history; failures leave the document untouched.
use api::EngineError;

use super::scene_doc_raw::{
    components_mut, default_component_table, dependents_of, ensure_component_table, entity_mut,
    materialize_controller, number_literal, parse_string_list, parse_value,
};
use super::scene_doc_types::{ADDABLE_COMPONENTS, SceneDoc, scene_err};
use super::scene_doc_values::render;
impl SceneDoc {
    pub fn set_field(
        &mut self,
        key: &str,
        comp: &str,
        field: &str,
        raw: &str,
    ) -> Result<String, EngineError> {
        let view = self
            .entity(key)
            .ok_or_else(|| scene_err(format!("entity not found: {key}"), "pick a scene entity"))?;
        let mut candidate = self.doc.clone();
        let entity = entity_mut(&mut candidate, key)?;
        if comp == "controller" {
            let ctrl = materialize_controller(entity, &view)?;
            if field == "module" {
                let value = toml::Value::String(raw.trim().to_string());
                ctrl.insert("module".into(), value.clone());
                self.commit(candidate)?;
                return Ok(format!("{key}.controller.module = {}", render(&value)));
            }
            if field == "events" {
                let value = parse_string_list(raw)?;
                ctrl.insert("events".into(), value.clone());
                self.commit(candidate)?;
                return Ok(format!("{key}.controller.events = {}", render(&value)));
            }
            let state = ctrl
                .entry("state".to_string())
                .or_insert_with(|| toml::Value::Table(toml::map::Map::new()))
                .as_table_mut()
                .ok_or_else(|| scene_err("controller state is not a table", "fix scene TOML"))?;
            let old = state.get(field).cloned();
            let value = parse_value(&old, raw)?;
            state.insert(field.to_string(), value.clone());
            self.commit(candidate)?;
            return Ok(format!("{key}.controller.{field} = {}", render(&value)));
        }
        let table = ensure_component_table(entity, &view, comp)?;
        let old = table.get(field).cloned();
        let value = parse_value(&old, raw)?;
        table.insert(field.to_string(), value.clone());
        self.commit(candidate)?;
        Ok(format!("{key}.{comp}.{field} = {}", render(&value)))
    }

    /// Add a component with schema/legacy defaults; dependencies validated.
    pub fn add_component(&mut self, key: &str, comp: &str) -> Result<String, EngineError> {
        if !ADDABLE_COMPONENTS.contains(&comp) {
            return Err(scene_err(
                format!("component not addable here: {comp}"),
                "use transform, sprite, velocity, collider, controller or props",
            ));
        }
        let mut candidate = self.doc.clone();
        let entity = entity_mut(&mut candidate, key)?;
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
            self.commit(candidate)?;
            return Ok(format!("added controller to {key}"));
        }
        let comps = components_mut(entity)?;
        if comps.contains_key(comp) {
            return Err(scene_err(
                format!("{key} already has {comp}"),
                "drop onto another entity or edit the existing component",
            ));
        }
        let table = default_component_table(comp, key)?;
        comps.insert(comp.to_string(), toml::Value::Table(table));
        self.commit(candidate)?;
        Ok(format!("added {comp} to {key}"))
    }

    /// Remove an explicit component; dependent components must be resolved
    /// explicitly first (E013) unless `remove_component_cascade` is used.
    pub fn remove_component(&mut self, key: &str, comp: &str) -> Result<String, EngineError> {
        let removed = self.remove_component_inner(key, comp, false)?;
        Ok(format!("removed {} from {key}", removed.join(",")))
    }

    /// Remove a component and every dependent component (dependency order);
    /// returns the concrete list of removed components.
    pub fn remove_component_cascade(
        &mut self,
        key: &str,
        comp: &str,
    ) -> Result<Vec<String>, EngineError> {
        self.remove_component_inner(key, comp, true)
    }

    fn remove_component_inner(
        &mut self,
        key: &str,
        comp: &str,
        cascade: bool,
    ) -> Result<Vec<String>, EngineError> {
        if !ADDABLE_COMPONENTS.contains(&comp) {
            return Err(scene_err(
                format!("component not addable here: {comp}"),
                "use a schema component",
            ));
        }
        let view = self
            .entity(key)
            .ok_or_else(|| scene_err(format!("entity not found: {key}"), "pick a scene entity"))?;
        let raw_has = |name: &str| {
            self.doc
                .get("entities")
                .and_then(|v| v.as_array())
                .and_then(|list| {
                    list.iter()
                        .find(|e| e.get("key").and_then(|k| k.as_str()) == Some(key))
                })
                .is_some_and(|e| {
                    if name == "controller" {
                        e.get("controller").is_some()
                    } else {
                        e.get("components")
                            .and_then(|c| c.as_table())
                            .is_some_and(|c| c.contains_key(name))
                    }
                })
        };
        if comp == "controller" {
            if !raw_has("controller") {
                return Err(scene_err(
                    format!("controller on {key} is inherited from preset or absent"),
                    "change the preset instead of removing the inherited controller",
                ));
            }
            let mut candidate = self.doc.clone();
            let entity = entity_mut(&mut candidate, key)?;
            if let Some(table) = entity.as_table_mut() {
                table.remove("controller");
            }
            self.commit(candidate)?;
            return Ok(vec!["controller".into()]);
        }
        let dependents = dependents_of(&view, comp);
        if !cascade && !dependents.is_empty() {
            return Err(EngineError::new(
                "E013",
                format!("{comp} on {key} is required by {}", dependents.join(", ")),
                format!(
                    "remove {} first or call remove_component_cascade",
                    dependents.join(", ")
                ),
            ));
        }
        if !raw_has(comp) {
            return Err(scene_err(
                format!("{comp} on {key} is inherited from preset or absent"),
                "change the preset instead of removing an inherited component",
            ));
        }
        let mut to_remove = if cascade {
            dependents.clone()
        } else {
            Vec::new()
        };
        to_remove.push(comp.to_string());
        let mut candidate = self.doc.clone();
        let entity = entity_mut(&mut candidate, key)?;
        let Some(components) = entity.get_mut("components").and_then(|v| v.as_table_mut()) else {
            return Err(scene_err(
                format!("{key} has no {comp} component"),
                "nothing to remove",
            ));
        };
        let mut removed = Vec::new();
        for name in &to_remove {
            if components.remove(name.as_str()).is_some() {
                removed.push(name.clone());
            }
        }
        self.commit(candidate)?;
        Ok(removed)
    }
    /// Move/transform an entity in game coordinates (pixels).
    pub fn set_transform(&mut self, key: &str, x: f64, y: f64) -> Result<String, EngineError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(scene_err(
                "transform coordinates must be finite",
                "use pixel numbers",
            ));
        }
        let view = self
            .entity(key)
            .ok_or_else(|| scene_err(format!("entity not found: {key}"), "pick a scene entity"))?;
        if !view.components.iter().any(|c| c.name == "transform") {
            return Err(scene_err(
                format!("{key} has no Transform"),
                "add transform first or insert a positioned preset",
            ));
        }
        let mut candidate = self.doc.clone();
        let entity = entity_mut(&mut candidate, key)?;
        let table = ensure_component_table(entity, &view, "transform")?;
        let xv = number_literal(x);
        let yv = number_literal(y);
        table.insert("x".into(), xv.clone());
        table.insert("y".into(), yv.clone());
        self.commit(candidate)?;
        Ok(format!("{key}.transform = {},{}", render(&xv), render(&yv)))
    }
}
