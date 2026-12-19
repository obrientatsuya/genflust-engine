//! Controller association: module file validation, event interests and
//! serializable initial state (written as [entities.controller.state]).
use std::collections::BTreeMap;

use api::EngineError;

use super::scene_doc_raw::{entity_mut, materialize_controller};
use super::scene_doc_types::{SceneDoc, scene_err};
use super::scene_doc_values::prop_toml;
impl SceneDoc {
    pub fn set_controller(
        &mut self,
        key: &str,
        module: &str,
        events: Vec<String>,
        state: BTreeMap<String, core::PropValue>,
    ) -> Result<String, EngineError> {
        if module.trim().is_empty() {
            return Err(scene_err(
                "controller module cannot be empty",
                "use controllers/<module>.luau",
            ));
        }
        let mut candidate = self.doc.clone();
        let entity = entity_mut(&mut candidate, key)?;
        let table = entity
            .as_table_mut()
            .ok_or_else(|| scene_err("entity is not a table", "fix scene TOML"))?;
        let mut ctrl = toml::map::Map::new();
        ctrl.insert("module".into(), toml::Value::String(module.to_string()));
        ctrl.insert(
            "events".into(),
            toml::Value::Array(events.into_iter().map(toml::Value::String).collect()),
        );
        if !state.is_empty() {
            let mut state_table = toml::map::Map::new();
            for (name, value) in &state {
                state_table.insert(name.clone(), prop_toml(value));
            }
            ctrl.insert("state".into(), toml::Value::Table(state_table));
        }
        table.insert("controller".into(), toml::Value::Table(ctrl));
        self.commit(candidate)?;
        Ok(format!("{key}.controller = {module}"))
    }

    pub fn set_controller_events(
        &mut self,
        key: &str,
        events: Vec<String>,
    ) -> Result<String, EngineError> {
        let view = self
            .entity(key)
            .ok_or_else(|| scene_err(format!("entity not found: {key}"), "pick a scene entity"))?;
        if !view.components.iter().any(|c| c.name == "controller") {
            return Err(scene_err(
                format!("{key} has no controller"),
                "add controller first",
            ));
        }
        let mut candidate = self.doc.clone();
        let entity = entity_mut(&mut candidate, key)?;
        let ctrl = materialize_controller(entity, &view)?;
        ctrl.insert(
            "events".into(),
            toml::Value::Array(events.into_iter().map(toml::Value::String).collect()),
        );
        self.commit(candidate)?;
        Ok(format!("{key}.controller.events updated"))
    }

    pub fn set_controller_state(
        &mut self,
        key: &str,
        state: BTreeMap<String, core::PropValue>,
    ) -> Result<String, EngineError> {
        let view = self
            .entity(key)
            .ok_or_else(|| scene_err(format!("entity not found: {key}"), "pick a scene entity"))?;
        if !view.components.iter().any(|c| c.name == "controller") {
            return Err(scene_err(
                format!("{key} has no controller"),
                "add controller first",
            ));
        }
        let mut candidate = self.doc.clone();
        let entity = entity_mut(&mut candidate, key)?;
        let ctrl = materialize_controller(entity, &view)?;
        let mut state_table = toml::map::Map::new();
        for (name, value) in &state {
            state_table.insert(name.clone(), prop_toml(value));
        }
        ctrl.insert("state".into(), toml::Value::Table(state_table));
        self.commit(candidate)?;
        Ok(format!("{key}.controller.state updated"))
    }
}
