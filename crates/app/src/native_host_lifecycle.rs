//! Ciclo de vida/L0 do host nativo (ENG-12-02/13).

use super::*;

impl NativePluginHost {
    pub fn disable(&mut self, name: &str) -> Result<(), EngineError> {
        if !self.slots.contains_key(name) {
            return Err(EngineError::new(
                "E194",
                format!("plugin nativo desconhecido: {name}"),
                "use engine plugin list",
            ));
        }
        if self.slots.get(name).map(|s| s.phase) != Some(NativePhase::Active) {
            return Ok(());
        }
        let dependents: Vec<String> = self
            .slots
            .values()
            .filter(|s| s.phase == NativePhase::Active && s.requires.iter().any(|r| r == name))
            .map(|s| s.name.clone())
            .collect();
        if !dependents.is_empty() {
            return Err(EngineError::new(
                "E199",
                format!(
                    "plugin nativo {name} ainda é exigido por: {}",
                    dependents.join(", ")
                ),
                "desative os dependentes primeiro",
            ));
        }
        let result = (self.slots.get_mut(name).expect("slot existe").deactivate)();
        let slot = self.slots.get_mut(name).expect("slot existe");
        slot.phase = NativePhase::Inactive;
        self.order.retain(|n| n != name);
        self.events
            .push(NativeLifecycleEvent::Deactivated(name.to_string()));
        if let Err(msg) = result {
            self.events
                .push(NativeLifecycleEvent::Failed(name.to_string(), msg.clone()));
            return Err(EngineError::new(
                "E198",
                format!("plugin nativo {name} falhou ao desativar: {msg}"),
                "estado do plugin foi limpo; verifique o hook",
            ));
        }
        Ok(())
    }

    pub fn shutdown(&mut self) {
        let active: Vec<String> = self.order.iter().rev().cloned().collect();
        for name in active {
            let _ = self.disable(&name);
        }
    }

    pub fn active_names(&self) -> Vec<String> {
        self.order.clone()
    }

    pub fn active_l0(&self) -> Vec<(String, String)> {
        self.order
            .iter()
            .filter_map(|name| {
                let slot = self.slots.get(name)?;
                (slot.phase == NativePhase::Active)
                    .then(|| slot.l0_content.clone().map(|text| (name.clone(), text)))
                    .flatten()
            })
            .collect()
    }

    pub fn phase(&self, name: &str) -> Option<NativePhase> {
        self.slots.get(name).map(|s| s.phase)
    }

    pub fn events(&self) -> &[NativeLifecycleEvent] {
        &self.events
    }

    pub fn registered_names(&self) -> Vec<String> {
        self.slots.keys().cloned().collect()
    }

    pub fn validate_l0_for(name: &str) -> Result<(), EngineError> {
        let desc = NATIVE_PLUGINS
            .iter()
            .find(|d| d.name == name)
            .ok_or_else(|| {
                EngineError::new(
                    "E194",
                    format!("plugin nativo desconhecido: {name}"),
                    "use plugin list",
                )
            })?;
        if let Some(path) = desc.l0 {
            let text = format!(
                "# {}\n{} (api {}; versao {}; {path})\n",
                desc.name, desc.description, desc.api, desc.version
            );
            validate_l0(name, &text)
        } else {
            Ok(())
        }
    }
}
