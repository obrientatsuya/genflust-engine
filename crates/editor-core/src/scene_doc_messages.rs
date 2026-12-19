//! Declared message routes: name, target and scalar payload validated by the
//! exact runtime contract (`core::validate_message`, E019).
use std::collections::BTreeMap;

use api::EngineError;

use super::scene_doc_types::{SceneDoc, scene_err};

impl SceneDoc {
    /// Add a declared message route. Payload and name use the exact runtime
    /// contract (`core::validate_message`, E019); target must exist in scene.
    pub fn add_message(
        &mut self,
        key: &str,
        name: &str,
        target: &str,
        payload: BTreeMap<String, toml::Value>,
    ) -> Result<String, EngineError> {
        let payload_core = to_payload(payload.clone())?;
        core::validate_message(name, &payload_core)?;
        if !self.entities().iter().any(|e| e.key == target) {
            return Err(EngineError::new(
                "E019",
                format!(
                    "entidade {key}: mensagem '{name}' aponta para destino inexistente: {target}"
                ),
                "declare a entidade destino ou ajuste [[entities.messages]]",
            ));
        }
        let mut candidate = self.doc.clone();
        let entity = super::scene_doc_raw::entity_mut(&mut candidate, key)?;
        let table = entity
            .as_table_mut()
            .ok_or_else(|| scene_err("entity is not a table", "fix scene TOML"))?;
        let mut msg = toml::map::Map::new();
        msg.insert("name".into(), toml::Value::String(name.to_string()));
        msg.insert("target".into(), toml::Value::String(target.to_string()));
        if !payload.is_empty() {
            msg.insert(
                "payload".into(),
                toml::Value::Table(payload.into_iter().collect()),
            );
        }
        let messages = table
            .entry("messages".to_string())
            .or_insert_with(|| toml::Value::Array(Vec::new()))
            .as_array_mut()
            .ok_or_else(|| scene_err("messages is not an array", "use [[entities.messages]]"))?;
        messages.push(toml::Value::Table(msg));
        self.commit(candidate)?;
        Ok(format!("{key}.message {name} -> {target}"))
    }

    pub fn remove_message(&mut self, key: &str, index: usize) -> Result<String, EngineError> {
        let mut candidate = self.doc.clone();
        let entity = super::scene_doc_raw::entity_mut(&mut candidate, key)?;
        let messages = entity
            .get_mut("messages")
            .and_then(|v| v.as_array_mut())
            .ok_or_else(|| scene_err(format!("{key} has no messages"), "nothing to remove"))?;
        if index >= messages.len() {
            return Err(scene_err(
                format!("message index out of range: {index}"),
                "pick an existing message",
            ));
        }
        messages.remove(index);
        if messages.is_empty()
            && let Some(table) = entity.as_table_mut()
        {
            table.remove("messages");
        }
        self.commit(candidate)?;
        Ok(format!("removed message {index} from {key}"))
    }
}

fn to_payload(map: BTreeMap<String, toml::Value>) -> Result<core::Payload, EngineError> {
    let mut out = BTreeMap::new();
    for (key, value) in map {
        let prop = match value {
            toml::Value::Boolean(b) => core::PropValue::Bool(b),
            toml::Value::Integer(i) => core::PropValue::Int(i),
            toml::Value::Float(f) if f.is_finite() => core::PropValue::Float(f),
            toml::Value::String(s) => core::PropValue::Str(s),
            _ => {
                return Err(EngineError::new(
                    "E019",
                    format!("valor de payload precisa ser escalar em {key}"),
                    "envie até 16 campos escalares",
                ));
            }
        };
        out.insert(key, prop);
    }
    Ok(out)
}
