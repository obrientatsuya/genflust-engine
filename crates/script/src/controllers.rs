//! Controladores por entidade (§3.8): um controlador, estado fora de
//! closures, callbacks opcionais e `unload` uma vez mesmo quando falha.

use api::EngineError;
use ecs::{ControllerConfig, EntityId};
use mlua::Table;

use crate::ScriptHost;

#[derive(Clone)]
pub(crate) struct Instance {
    pub(crate) module: String,
    pub(crate) state: Table,
    pub(crate) events: Vec<String>,
}

impl ScriptHost {
    /// Sincroniza instâncias com a cena atual: cria, troca e encerra sem
    /// deixar callbacks órfãos (ENG-03-01-S04 / ENG-03-03-S03).
    pub fn sync_controllers(
        &self,
        configs: &[(EntityId, ControllerConfig)],
    ) -> Result<(), EngineError> {
        let keep: Vec<u32> = configs.iter().map(|(e, _)| e.index()).collect();
        let stale: Vec<u32> = self
            .instances
            .borrow()
            .keys()
            .copied()
            .filter(|i| !keep.contains(i))
            .collect();
        let mut first_error = None;
        for index in stale {
            if let Err(e) = self.unload_index(index) {
                first_error.get_or_insert(e);
            }
        }
        for (entity, config) in configs {
            let same = self
                .instances
                .borrow()
                .get(&entity.index())
                .is_some_and(|i| i.module == config.module);
            if same {
                if let Some(inst) = self.instances.borrow_mut().get_mut(&entity.index()) {
                    inst.events = config.events.clone();
                }
                continue;
            }
            if let Err(e) = self.unload_index(entity.index()) {
                first_error.get_or_insert(e);
            }
            if let Err(e) = self.create(*entity, config) {
                first_error.get_or_insert(e);
            }
        }
        match first_error {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    fn create(&self, entity: EntityId, config: &ControllerConfig) -> Result<(), EngineError> {
        let module = self.module_table(&config.module)?;
        let state = match module.get::<mlua::Value>("new") {
            Ok(mlua::Value::Function(new)) => match new
                .call::<mlua::Value>(entity.raw())
                .map_err(|e| self.take_error(&format!("controllers/{}.luau", config.module), e))?
            {
                mlua::Value::Table(t) => t,
                mlua::Value::Nil => self
                    .lua
                    .create_table()
                    .map_err(|e| self.take_error("controllers", e))?,
                _ => return Err(invalid("new", "retorne uma tabela de estado")),
            },
            Ok(mlua::Value::Nil) => self
                .lua
                .create_table()
                .map_err(|e| self.take_error("controllers", e))?,
            Ok(_) => return Err(invalid("new", "declare uma função ou remova o campo")),
            Err(e) => return Err(invalid("new", &format!("{e}"))),
        };
        self.instances.borrow_mut().insert(
            entity.index(),
            Instance {
                module: config.module.clone(),
                state: state.clone(),
                events: config.events.clone(),
            },
        );
        if let Err(e) = self.call2(&module, &state, "load", entity.raw(), &config.module) {
            self.instances.borrow_mut().remove(&entity.index());
            return Err(e);
        }
        Ok(())
    }

    fn unload_index(&self, index: u32) -> Result<(), EngineError> {
        let Some(inst) = self.instances.borrow_mut().remove(&index) else {
            return Ok(());
        };
        let raw = {
            let world = self.world.lock().expect("poisoned");
            world
                .active()
                .into_iter()
                .find(|e| e.index() == index)
                .map(|e| e.raw())
                .unwrap_or(0)
        };
        let module = self.module_table(&inst.module)?;
        let result = self.call2(&module, &inst.state, "unload", raw, &inst.module);
        // A limpeza do host não depende do sucesso do unload (§3.8).
        result
    }

    pub fn clear_controllers(&self) {
        self.instances.borrow_mut().clear();
        self.modules.borrow_mut().clear();
    }

    pub fn call_controllers_update(&self, dt: f64) -> Result<(), EngineError> {
        let rows: Vec<(u32, String, Table)> = self
            .instances
            .borrow()
            .iter()
            .map(|(index, inst)| (*index, inst.module.clone(), inst.state.clone()))
            .collect();
        for (index, module_name, state) in rows {
            let module = self.module_table(&module_name)?;
            let raw = self.raw_for(index);
            self.budget.store(0, std::sync::atomic::Ordering::Relaxed);
            self.current.set(Some(raw));
            let result = self.call_controller_update(&module, &state, raw, dt, &module_name);
            self.current.set(None);
            result?;
        }
        Ok(())
    }

    fn raw_for(&self, index: u32) -> u64 {
        let world = self.world.lock().expect("poisoned");
        world
            .active()
            .into_iter()
            .find(|e| e.index() == index)
            .map(|e| e.raw())
            .unwrap_or(0)
    }

    fn call2(
        &self,
        module: &Table,
        state: &Table,
        name: &str,
        raw: u64,
        module_name: &str,
    ) -> Result<(), EngineError> {
        let Some(func) = callback(module, name)? else {
            return Ok(());
        };
        let file = format!("controllers/{module_name}.luau");
        func.call::<()>((state.clone(), raw))
            .map_err(|e| self.take_error(&file, e))
    }

    fn call_controller_update(
        &self,
        module: &Table,
        state: &Table,
        raw: u64,
        dt: f64,
        module_name: &str,
    ) -> Result<(), EngineError> {
        let Some(func) = callback(module, "update")? else {
            return Ok(());
        };
        let file = format!("controllers/{module_name}.luau");
        func.call::<()>((state.clone(), raw, dt))
            .map_err(|e| self.take_error(&file, e))
    }
}

pub(crate) fn callback(module: &Table, name: &str) -> Result<Option<mlua::Function>, EngineError> {
    match module.get::<mlua::Value>(name) {
        Ok(mlua::Value::Nil) => Ok(None),
        Ok(mlua::Value::Function(f)) => Ok(Some(f)),
        Ok(_) => Err(invalid(name, "declare uma função ou remova o campo")),
        Err(e) => Err(EngineError::new(
            "E035",
            format!("controlador: campo {name}: {e}"),
            "declare callbacks como funções",
        )),
    }
}

fn invalid(name: &str, fix: &str) -> EngineError {
    EngineError::new(
        "E035",
        format!("controlador: {name} com assinatura inválida"),
        fix,
    )
}
