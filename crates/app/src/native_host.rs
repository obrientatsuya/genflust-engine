//! Host de plugins nativos oficiais (ENG-12-02/13): registro, habilitação em
//! ordem topológica, desabilitação (com proteção de dependentes), hooks de
//! ativação/desativação, eventos estáveis e L0 só de plugins ativos (E195–E199).

use std::collections::BTreeMap;

use api::EngineError;
use cli::EngineConfig;
use registry::native::{self, NATIVE_PLUGINS, NativePluginDesc};

type Hook = Box<dyn FnMut() -> Result<(), String>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeLifecycleEvent {
    Registered(String),
    Activated(String),
    Deactivated(String),
    Failed(String, String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativePhase {
    Inactive,
    Active,
    Failed,
}

struct Slot {
    name: String,
    requires: Vec<String>,
    feature: Option<&'static str>,
    l0_content: Option<String>,
    activate: Hook,
    deactivate: Hook,
    phase: NativePhase,
}

#[derive(Default)]
pub struct NativePluginHost {
    available: Vec<String>,
    slots: BTreeMap<String, Slot>,
    order: Vec<String>,
    events: Vec<NativeLifecycleEvent>,
}

#[path = "native_host_lifecycle.rs"]
mod lifecycle;

impl std::fmt::Debug for NativePluginHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativePluginHost")
            .field("available", &self.available)
            .field("order", &self.order)
            .field("events", &self.events)
            .finish()
    }
}

impl NativePluginHost {
    pub fn with_available(available: &[&str]) -> Self {
        Self {
            available: available.iter().map(|s| (*s).to_string()).collect(),
            slots: BTreeMap::new(),
            order: Vec::new(),
            events: Vec::new(),
        }
    }

    /// Registra os plugins oficiais e ativa os habilitados pelo projeto.
    pub fn load(config: &EngineConfig, available: &[&str]) -> Result<Self, EngineError> {
        let mut host = Self::with_available(available);
        for desc in NATIVE_PLUGINS {
            host.register_builtin(desc)?;
        }
        let active: Vec<String> = NATIVE_PLUGINS
            .iter()
            .filter(|d| native::is_enabled(d, &config.features, &config.plugins.enabled, available))
            .map(|d| d.name.to_string())
            .collect();
        for name in active {
            host.enable(&name)?;
        }
        validate_active_l0(&host)?;
        Ok(host)
    }

    pub fn register_builtin(&mut self, desc: &NativePluginDesc) -> Result<(), EngineError> {
        let l0 = desc.l0.map(|path| {
            format!(
                "# {}\n{} (api {}; versao {}; {path})\n",
                desc.name, desc.description, desc.api, desc.version
            )
        });
        self.register(
            desc.name,
            desc.requires,
            desc.feature,
            l0,
            || Ok(()),
            || Ok(()),
        )
    }

    /// Registro com hooks reais (também usado por testes de ciclo de vida).
    pub fn register(
        &mut self,
        name: &str,
        requires: &[&str],
        feature: Option<&'static str>,
        l0: Option<String>,
        activate: impl FnMut() -> Result<(), String> + 'static,
        deactivate: impl FnMut() -> Result<(), String> + 'static,
    ) -> Result<(), EngineError> {
        valid_name(name)?;
        if self.slots.contains_key(name) {
            return Err(EngineError::new(
                "E195",
                format!("plugin nativo já registrado: {name}"),
                "use outro nome de plugin",
            ));
        }
        self.slots.insert(
            name.to_string(),
            Slot {
                name: name.to_string(),
                requires: requires.iter().map(|s| (*s).to_string()).collect(),
                feature,
                l0_content: l0,
                activate: Box::new(activate),
                deactivate: Box::new(deactivate),
                phase: NativePhase::Inactive,
            },
        );
        self.events
            .push(NativeLifecycleEvent::Registered(name.to_string()));
        Ok(())
    }

    /// Ativa um plugin e suas dependências em ordem topológica estável.
    pub fn enable(&mut self, name: &str) -> Result<(), EngineError> {
        let (phase, feature, requires, l0) = {
            let Some(slot) = self.slots.get(name) else {
                return Err(EngineError::new(
                    "E194",
                    format!("plugin nativo desconhecido: {name}"),
                    "use engine plugin list",
                ));
            };
            (
                slot.phase,
                slot.feature,
                slot.requires.clone(),
                slot.l0_content.clone(),
            )
        };
        if phase == NativePhase::Active {
            return Ok(());
        }
        if let Some(feature) = feature
            && !self.available.iter().any(|f| f == feature)
        {
            return Err(EngineError::new(
                "E025",
                format!("plugin nativo {name} exige feature {feature} ausente no build"),
                format!("recompile a engine com --features {feature}"),
            ));
        }
        for dep in &requires {
            self.enable(dep)?;
        }
        if let Some(text) = &l0
            && let Err(err) = validate_l0(name, text)
        {
            self.slots.get_mut(name).expect("slot existe").phase = NativePhase::Failed;
            self.events.push(NativeLifecycleEvent::Failed(
                name.to_string(),
                err.msg.clone(),
            ));
            return Err(err);
        }
        let result = (self.slots.get_mut(name).expect("slot existe").activate)();
        match result {
            Ok(()) => {
                let slot = self.slots.get_mut(name).expect("slot existe");
                slot.phase = NativePhase::Active;
                self.order.push(name.to_string());
                self.events
                    .push(NativeLifecycleEvent::Activated(name.to_string()));
                Ok(())
            }
            Err(msg) => {
                self.slots.get_mut(name).expect("slot existe").phase = NativePhase::Failed;
                self.events
                    .push(NativeLifecycleEvent::Failed(name.to_string(), msg.clone()));
                Err(EngineError::new(
                    "E198",
                    format!("plugin nativo {name} falhou ao ativar: {msg}"),
                    "corrija o hook/build do plugin ou desative-o",
                ))
            }
        }
    }
}

impl Drop for NativePluginHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn valid_name(name: &str) -> Result<(), EngineError> {
    let ok = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if ok {
        Ok(())
    } else {
        Err(EngineError::new(
            "E195",
            format!("nome de plugin nativo inválido: {name}"),
            "use lower_snake_case [a-z0-9_]",
        ))
    }
}

fn validate_l0(name: &str, text: &str) -> Result<(), EngineError> {
    if text.trim().is_empty()
        || text.lines().count() > 32
        || !text.starts_with(&format!("# {name}\n"))
    {
        return Err(EngineError::new(
            "E197",
            format!("L0 inválido/vazio para plugin nativo ativo: {name}"),
            "declare L0 com cabeçalho `# nome` e conteúdo curto antes de ativar",
        ));
    }
    Ok(())
}

/// Verifica que todos os plugins ativos têm L0 válido (registro de smoke).
pub fn validate_active_l0(host: &NativePluginHost) -> Result<(), EngineError> {
    for name in host.active_names() {
        if let Some((_, text)) = host.active_l0().into_iter().find(|(n, _)| *n == name) {
            validate_l0(&name, &text)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "native_host_tests.rs"]
mod tests;
