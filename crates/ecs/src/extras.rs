//! Componentes de dados da fase 3 (ENGINE_VISION2 §3.7/§3.8): collider,
//! estado serializável do controlador, configuração e relações espaciais.
//!
//! Nenhum tipo aqui conhece Luau: são dados puros que entram no snapshot e
//! podem ser inspecionados por `engine state`/testes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::EntityId;
use math::Fixed;

/// AABB local de movimento (canto superior esquerdo em `Transform`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Collider {
    pub w: Fixed,
    pub h: Fixed,
    /// Corpo estático (parede): nunca é empurrado por outro colisor.
    pub solid: bool,
}

/// Valor persistente e serializável exposto por um controlador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PropValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
}

impl PropValue {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Int(v) => Some(*v as f64),
            Self::Float(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(v) => Some(v),
            _ => None,
        }
    }
}

/// Estado persistente de uma entidade/controlador (chaves estáveis).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Props(pub BTreeMap<String, PropValue>);

impl Props {
    pub fn get(&self, key: &str) -> Option<&PropValue> {
        self.0.get(key)
    }

    pub fn set(&mut self, key: impl Into<String>, value: PropValue) {
        self.0.insert(key.into(), value);
    }
}

/// Optional sound emitter component (ENG-06-08): data only, played explicitly
/// via `snd.play_source(e)`; attach/detach never changes sound/volume/channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioSource {
    pub sound: String,
    pub volume: f32,
    pub channel: String,
}

/// Configuração do controlador declarada na cena/preset.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ControllerConfig {
    pub module: String,
    /// Nomes de eventos que o controlador quer receber (vazio = nenhum).
    #[serde(default)]
    pub events: Vec<String>,
}

/// O que fazer com filhos quando o pai é removido (§3.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RemovePolicy {
    #[default]
    Detach,
    Destroy,
}

/// Vínculo espacial ativo: pai + offset local (preservado ou socket).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attach {
    pub parent: EntityId,
    pub offset_x: Fixed,
    pub offset_y: Fixed,
}
