//! Restore preset/schema defaults without materializing redundant overrides.
use api::EngineError;
use schema::SchemaRegistry;

use super::scene_doc_raw::{entity_mut, preset_component_value, preset_controller};
use super::scene_doc_types::{SceneDoc, scene_err};
use super::scene_doc_values::parse_literal;
impl SceneDoc {
    pub fn restore_default(
        &mut self,
        key: &str,
        comp: &str,
        field: &str,
    ) -> Result<String, EngineError> {
        let view = self
            .entity(key)
            .ok_or_else(|| scene_err(format!("entity not found: {key}"), "pick a scene entity"))?;
        let mut candidate = self.doc.clone();
        if comp == "props" {
            let empty;
            {
                let entity = entity_mut(&mut candidate, key)?;
                let props = entity
                    .get_mut("components")
                    .and_then(|v| v.as_table_mut())
                    .and_then(|c| c.get_mut("props"))
                    .and_then(|v| v.as_table_mut())
                    .ok_or_else(|| {
                        scene_err(format!("{key} has no props.{field}"), "nothing to restore")
                    })?;
                if props.remove(field).is_none() {
                    return Err(scene_err(
                        format!("{key}.props.{field} has no explicit override"),
                        "nothing to restore",
                    ));
                }
                empty = props.is_empty();
            }
            if empty {
                let entity = entity_mut(&mut candidate, key)?;
                if let Some(comps) = entity.get_mut("components").and_then(|v| v.as_table_mut()) {
                    comps.remove("props");
                }
            }
            self.commit(candidate)?;
            return Ok(format!("restored {key}.props.{field}"));
        }
        if comp == "controller" {
            let preset_ctrl = preset_controller(view.preset.as_deref());
            let remove_ctrl;
            {
                let entity = entity_mut(&mut candidate, key)?;
                let ctrl = entity
                    .get_mut("controller")
                    .and_then(|v| v.as_table_mut())
                    .ok_or_else(|| {
                        scene_err(format!("{key} has no controller"), "nothing to restore")
                    })?;
                if field == "state" {
                    ctrl.remove("state");
                } else {
                    ctrl.remove(field);
                    match (preset_ctrl.as_ref(), field) {
                        (Some((module, _events)), "module") => {
                            ctrl.insert("module".into(), toml::Value::String(module.clone()));
                        }
                        (Some((_, events)), "events") => {
                            ctrl.insert(
                                "events".into(),
                                toml::Value::Array(
                                    events.iter().cloned().map(toml::Value::String).collect(),
                                ),
                            );
                        }
                        (None, "events") => {}
                        _ => {
                            return Err(scene_err(
                                format!("{key}.controller.{field} has no default value"),
                                "keep an explicit module or remove the controller",
                            ));
                        }
                    }
                }
                remove_ctrl = ctrl.is_empty();
            }
            if remove_ctrl {
                let entity = entity_mut(&mut candidate, key)?;
                if let Some(table) = entity.as_table_mut() {
                    table.remove("controller");
                }
            }
            self.commit(candidate)?;
            return Ok(format!("restored {key}.controller.{field}"));
        }
        let schema_field = SchemaRegistry::builtin()
            .component(comp)
            .and_then(|c| c.fields.iter().find(|f| f.name == field))
            .cloned();
        let required_no_default = schema_field
            .as_ref()
            .is_some_and(|f| f.required && f.default.is_none());
        let remove_table;
        {
            let entity = entity_mut(&mut candidate, key)?;
            let table = entity
                .get_mut("components")
                .and_then(|v| v.as_table_mut())
                .and_then(|c| c.get_mut(comp))
                .and_then(|v| v.as_table_mut())
                .ok_or_else(|| {
                    scene_err(
                        format!("{key}.{comp} has no explicit override"),
                        "nothing to restore",
                    )
                })?;
            if table.remove(field).is_none() {
                return Err(scene_err(
                    format!("{key}.{comp}.{field} has no explicit override"),
                    "nothing to restore",
                ));
            }
            if required_no_default && !table.is_empty() {
                let fallback =
                    preset_component_value(view.preset.as_deref(), comp, field).or_else(|| {
                        schema_field
                            .as_ref()
                            .and_then(|f| f.default.and_then(parse_literal))
                    });
                match fallback {
                    Some(value) => {
                        table.insert(field.to_string(), value);
                    }
                    None => {
                        return Err(scene_err(
                            format!("{key}.{comp}.{field} has no default value"),
                            "keep an explicit value or remove the whole component",
                        ));
                    }
                }
            } else if required_no_default
                && preset_component_value(view.preset.as_deref(), comp, field).is_none()
            {
                return Err(scene_err(
                    format!("{key}.{comp}.{field} has no default value"),
                    "keep an explicit value or remove the whole component",
                ));
            }
            remove_table = table.is_empty();
        }
        if remove_table {
            let entity = entity_mut(&mut candidate, key)?;
            if let Some(comps) = entity.get_mut("components").and_then(|v| v.as_table_mut()) {
                comps.remove(comp);
            }
        }
        self.commit(candidate)?;
        Ok(format!("restored {key}.{comp}.{field}"))
    }
}
