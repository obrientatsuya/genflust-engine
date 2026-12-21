//! Validação pré-mutação do estado de controladores no snapshot (ENG-12-03).

use std::collections::BTreeMap;

use api::EngineError;
use ecs::World;
use script::StateValue;

pub(super) fn controller_states(
    world: &World,
    states: &BTreeMap<String, String>,
) -> Result<(), EngineError> {
    let active = world.active();
    for (entity, _config) in world.controllers() {
        let pos = active.iter().position(|e| *e == entity).unwrap_or(0);
        let key = world
            .name(entity)
            .ok()
            .flatten()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("#{pos}"));
        let Some(encoded) = states.get(&key) else {
            return Err(EngineError::new(
                "E181",
                format!("estado ausente para controlador em {key}"),
                "regenere o snapshot com a versão atual (schema 2)",
            ));
        };
        if !matches!(StateValue::decode(encoded)?, StateValue::Table(_)) {
            return Err(EngineError::new(
                "E180",
                format!("estado de controlador em {key} não é tabela"),
                "regenere o snapshot",
            ));
        }
    }
    Ok(())
}
