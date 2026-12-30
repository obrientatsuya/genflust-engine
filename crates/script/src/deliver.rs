use api::EngineError;
use ecs::{EntityId, Lifecycle, PropValue};
use mlua::Table;

use crate::ScriptHost;
use crate::bind_game::payload_lua;
use crate::controllers::callback;

impl ScriptHost {
    /// Entrega filas do próximo tick e registra a trilha causal.
    pub fn deliver(&self) -> Result<(), EngineError> {
        let (messages, events) = {
            let mut bus = self.bus.lock().expect("poisoned");
            (bus.take_messages(), bus.take_events())
        };
        for message in messages {
            self.bus.lock().expect("poisoned").observe(
                "message",
                message.origin,
                &message.name,
                message.payload.clone(),
            );
            let alive = {
                let world = self.world.lock().expect("poisoned");
                matches!(world.lifecycle(message.target), Ok(Lifecycle::Active))
            };
            if !alive {
                self.bus.lock().expect("poisoned").observe(
                    "message_dropped",
                    message.origin,
                    &message.name,
                    message.payload.clone(),
                );
                continue;
            }
            let Some(inst) = self
                .instances
                .borrow()
                .get(&message.target.index())
                .cloned()
            else {
                let mut payload = message.payload.clone();
                payload.insert("reason".into(), ecs::PropValue::Str("no_controller".into()));
                self.bus.lock().expect("poisoned").observe(
                    "message_dropped",
                    message.origin,
                    &message.name,
                    payload,
                );
                continue;
            };
            let module = self.module_table(&inst.module)?;
            let payload = payload_lua(&self.lua, &message.payload)
                .map_err(|e| self.take_error("controllers", e))?;
            self.current.set(Some(message.target.raw()));
            let result = self.call_message(
                &module,
                &inst.state,
                message.target.raw(),
                &message.name,
                &payload,
                &inst.module,
            );
            self.current.set(None);
            result?;
        }
        for event in events {
            self.bus.lock().expect("poisoned").observe(
                "event",
                event.origin,
                &event.name,
                event.payload.clone(),
            );
            let payload = payload_lua(&self.lua, &event.payload)
                .map_err(|e| self.take_error("controllers", e))?;
            self.call_global("on_event", (event.name.clone(), payload.clone()))?;
            let rows: Vec<(String, Table, u64)> = self
                .instances
                .borrow()
                .iter()
                .filter(|(_, inst)| inst.events.iter().any(|n| n == &event.name))
                .map(|(_, inst)| (inst.module.clone(), inst.state.clone(), inst.raw))
                .collect();
            for (module_name, state, raw) in rows {
                let module = self.module_table(&module_name)?;
                let origin = event.origin.map(|e| e.raw()).unwrap_or(0);
                self.current.set(event.origin.map(|e| e.raw()));
                let result = self.call_event(
                    &module,
                    &state,
                    raw,
                    origin,
                    &event.name,
                    &payload,
                    &module_name,
                );
                self.current.set(None);
                result?;
            }
        }
        Ok(())
    }

    pub fn take_observed(&self) -> Vec<core::Observation> {
        self.bus.lock().expect("poisoned").take_observed()
    }

    pub fn take_pending_scene(&self) -> Option<String> {
        self.pending_scene.lock().expect("poisoned").take()
    }

    /// Recoloca um pedido de troca de cena (rollback de `eval`).
    pub fn set_pending_scene(&self, name: String) {
        *self.pending_scene.lock().expect("poisoned") = Some(name);
    }

    /// Propriedades extraíveis para testes/snapshot (sem ponteiros da VM).
    pub fn props(&self, entity: EntityId) -> Option<Vec<(String, PropValue)>> {
        let world = self.world.lock().expect("poisoned");
        world
            .props(entity)
            .ok()
            .map(|p| p.0.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
    }

    pub(crate) fn module_table(&self, name: &str) -> Result<Table, EngineError> {
        if let Some(table) = self.modules.borrow().get(name) {
            return Ok(table.clone());
        }
        if name.contains("..") || name.contains('/') || name.contains('\\') {
            return Err(EngineError::new(
                "E034",
                format!("module de controlador invalido: {name}"),
                "use lower_snake_case dentro de controllers/",
            ));
        }
        let rel = format!("controllers/{name}.luau");
        let chunk = self.source.chunk(&rel).map_err(|e| {
            if e.code == "E050" {
                EngineError::new(
                    "E036",
                    format!("nao consegui carregar controlador {name}: {}", e.msg),
                    format!("crie {rel}"),
                )
            } else {
                e
            }
        })?;
        let mode = if chunk.binary {
            mlua::ChunkMode::Binary
        } else {
            mlua::ChunkMode::Text
        };
        let table: Table = self
            .lua
            .load(chunk.bytes.as_slice())
            .set_mode(mode)
            .set_name(rel.clone())
            .eval()
            .map_err(|e| self.take_error(&rel, e))?;
        self.modules
            .borrow_mut()
            .insert(name.to_string(), table.clone());
        Ok(table)
    }

    fn call_message(
        &self,
        module: &Table,
        state: &Table,
        raw: u64,
        name: &str,
        payload: &Table,
        module_name: &str,
    ) -> Result<(), EngineError> {
        let Some(func) = callback(module, "on_message")? else {
            return Ok(());
        };
        let file = format!("controllers/{module_name}.luau");
        func.call::<()>((state.clone(), raw, name, payload.clone()))
            .map_err(|e| self.take_error(&file, e))
    }

    #[allow(clippy::too_many_arguments)]
    fn call_event(
        &self,
        module: &Table,
        state: &Table,
        raw: u64,
        origin: u64,
        name: &str,
        payload: &Table,
        module_name: &str,
    ) -> Result<(), EngineError> {
        let Some(func) = callback(module, "on_event")? else {
            return Ok(());
        };
        let file = format!("controllers/{module_name}.luau");
        func.call::<()>((state.clone(), raw, origin, name, payload.clone()))
            .map_err(|e| self.take_error(&file, e))
    }

    /// `on_event(name, payload)` global do `main.luau`: erro do script vira
    /// diagnóstico (E050) em vez de sumir em silêncio (R13/R18).
    fn call_global<A: mlua::IntoLuaMulti>(&self, name: &str, args: A) -> Result<(), EngineError> {
        let Ok(value) = self.lua.globals().get::<mlua::Value>(name) else {
            return Ok(());
        };
        let Some(func) = value.as_function() else {
            return Ok(());
        };
        func.call::<()>(args)
            .map_err(|e| self.take_error("main.luau", e))
    }
}
