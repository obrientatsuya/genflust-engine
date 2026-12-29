//! Snapshot/restore do estado `self` dos controladores (ENG-12-03).

use std::collections::BTreeMap;

use api::EngineError;
use ecs::{ControllerConfig, EntityId};

use crate::ScriptHost;
use crate::controllers::Instance;
use crate::state::{StateValue, from_table, to_table};

fn key_for(name: Option<&str>, position: usize) -> String {
    match name {
        Some(n) if !n.is_empty() => n.to_string(),
        _ => format!("#{position}"),
    }
}

impl ScriptHost {
    /// Captura o estado serializável de cada controlador ativo, por key de cena
    /// (ou `#ordem` para entidades sem nome). Não altera a simulação.
    pub fn snapshot_controllers(&self) -> Result<BTreeMap<String, String>, EngineError> {
        let rows: Vec<(u32, String)> = {
            let world = self.world.lock().expect("poisoned");
            world
                .active()
                .into_iter()
                .enumerate()
                .map(|(pos, id)| {
                    let name = world.name(id).ok().flatten();
                    (id.index(), key_for(name, pos))
                })
                .collect()
        };
        let instances = self.instances.borrow();
        let mut out = BTreeMap::new();
        for (index, key) in rows {
            if let Some(inst) = instances.get(&index) {
                let value = from_table(&inst.state)?;
                out.insert(key, value.encode());
            }
        }
        Ok(out)
    }

    /// Restaura os controladores sem chamar `new`/`load`/`unload`: recria as
    /// tabelas `self` a partir do snapshot e mantém módulos sem estado mutável.
    pub fn restore_controllers(
        &self,
        configs: &[(EntityId, ControllerConfig)],
        states: &BTreeMap<String, String>,
    ) -> Result<(), EngineError> {
        self.instances.borrow_mut().clear();
        self.modules.borrow_mut().clear();
        let rows: Vec<(EntityId, String)> = {
            let world = self.world.lock().expect("poisoned");
            world
                .active()
                .into_iter()
                .enumerate()
                .map(|(pos, id)| {
                    let name = world.name(id).ok().flatten();
                    (id, key_for(name, pos))
                })
                .collect()
        };
        let key_by_index: BTreeMap<u32, String> = rows
            .into_iter()
            .map(|(id, key)| (id.index(), key))
            .collect();
        for (entity, config) in configs {
            let key = key_by_index.get(&entity.index()).ok_or_else(|| {
                EngineError::new(
                    "E181",
                    format!(
                        "controlador sem entidade ativa no restore: {}",
                        config.module
                    ),
                    "regere o snapshot com a cena atual",
                )
            })?;
            let encoded = states.get(key).ok_or_else(|| {
                EngineError::new(
                    "E181",
                    format!("estado ausente para controlador em {key}"),
                    "regere o snapshot com a versão atual (schema 2)",
                )
            })?;
            let value = StateValue::decode(encoded)?;
            if !matches!(value, StateValue::Table(_)) {
                return Err(EngineError::new(
                    "E180",
                    format!("estado de controlador em {key} não é tabela"),
                    "regere o snapshot",
                ));
            }
            let module = self.module_table(&config.module)?;
            let state = to_table(&self.lua, &value)?;
            self.instances.borrow_mut().insert(
                entity.index(),
                Instance {
                    module: config.module.clone(),
                    state,
                    events: config.events.clone(),
                    raw: entity.raw(),
                },
            );
            let _ = module;
        }
        Ok(())
    }
}
