//! Filas de gameplay (§3.2/§3.9): mensagens dirigidas e eventos com entrega
//! no início do próximo tick. Nunca chamam Luau recursivamente; overflow e
//! payload inválido são erros reproduzíveis (R11/R18).

use std::collections::BTreeMap;

use api::EngineError;
use ecs::{EntityId, PropValue};

pub type Payload = BTreeMap<String, PropValue>;

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub target: EntityId,
    pub origin: Option<EntityId>,
    pub name: String,
    pub payload: Payload,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GameEvent {
    pub origin: Option<EntityId>,
    pub name: String,
    pub payload: Payload,
}

/// Registro causal para `engine log` (fato/mensagem derivados de uma origem).
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    pub kind: String,
    pub origin: Option<EntityId>,
    pub name: String,
    pub payload: Payload,
}

/// Fila determinística: ordem de emissão estável, sem subprocesso/reentrada.
pub struct GameBus {
    messages: Vec<Message>,
    events: Vec<GameEvent>,
    observed: Vec<Observation>,
    cap: usize,
}

impl Default for GameBus {
    fn default() -> Self {
        Self::new(1024)
    }
}

impl GameBus {
    pub fn new(cap: usize) -> Self {
        Self {
            messages: Vec::new(),
            events: Vec::new(),
            observed: Vec::new(),
            cap: cap.max(1),
        }
    }

    pub fn send(
        &mut self,
        target: EntityId,
        origin: Option<EntityId>,
        name: &str,
        payload: Payload,
    ) -> Result<(), EngineError> {
        validate(name, &payload)?;
        if self.messages.len() >= self.cap {
            return Err(overflow("mensagens"));
        }
        self.messages.push(Message {
            target,
            origin,
            name: name.to_string(),
            payload,
        });
        Ok(())
    }

    pub fn emit(
        &mut self,
        origin: Option<EntityId>,
        name: &str,
        payload: Payload,
    ) -> Result<(), EngineError> {
        validate(name, &payload)?;
        if self.events.len() >= self.cap {
            return Err(overflow("eventos"));
        }
        self.events.push(GameEvent {
            origin,
            name: name.to_string(),
            payload,
        });
        Ok(())
    }

    pub fn observe(&mut self, kind: &str, origin: Option<EntityId>, name: &str, payload: Payload) {
        if self.observed.len() < self.cap {
            self.observed.push(Observation {
                kind: kind.to_string(),
                origin,
                name: name.to_string(),
                payload,
            });
        }
    }

    pub fn take_messages(&mut self) -> Vec<Message> {
        std::mem::take(&mut self.messages)
    }

    pub fn take_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn take_observed(&mut self) -> Vec<Observation> {
        std::mem::take(&mut self.observed)
    }

    pub fn clear(&mut self) {
        self.messages.clear();
        self.events.clear();
        self.observed.clear();
    }

    pub fn len(&self) -> usize {
        self.messages.len() + self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Payload é um mapa curto de valores serializáveis; tabela/função é
/// rejeitada pelo binding antes de entrar na fila (#183).
fn validate(name: &str, payload: &Payload) -> Result<(), EngineError> {
    if name.trim().is_empty() {
        return Err(EngineError::new(
            "E019",
            "mensagem/evento sem nome",
            "use msg.send(destino, \"nome\", {...})",
        ));
    }
    if payload.len() > 16 {
        return Err(EngineError::new(
            "E019",
            format!("payload grande demais: {} campos", payload.len()),
            "envie até 16 campos escalares",
        ));
    }
    for (key, value) in payload {
        if key.len() > 32 {
            return Err(EngineError::new(
                "E019",
                format!("campo de payload grande demais: {key}"),
                "use nomes com até 32 caracteres",
            ));
        }
        if let PropValue::Str(text) = value
            && text.len() > 128
        {
            return Err(EngineError::new(
                "E019",
                format!("texto de payload grande demais em {key}"),
                "use até 128 caracteres",
            ));
        }
    }
    Ok(())
}

fn overflow(kind: &str) -> EngineError {
    EngineError::new(
        "E019",
        format!("fila de {kind} estourou"),
        "reduza emissões por tick ou aumente o limite do projeto",
    )
}
