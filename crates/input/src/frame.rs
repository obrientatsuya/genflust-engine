//! Tipos de frame/snapshot de input (ENG-12-04).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use crate::player::PlayerInputSnapshot;

/// Transição com identidade de jogador (replay/rollback multi-jogador).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerInputEvent {
    pub frame: u64,
    pub player: u8,
    pub key: String,
    pub down: bool,
}

/// Frame de teclas de um jogador (seguradas + bordas do tick) trocado com a
/// camada de rede/rollback; não depende do crate `net`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct FrameKeys {
    pub held: Vec<String>,
    pub pressed: Vec<String>,
    pub released: Vec<String>,
}

/// Snapshot completo do input: contador + estado de todos os jogadores.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct InputSnapshot {
    #[serde(default)]
    pub frame: u64,
    #[serde(default)]
    pub players: BTreeMap<u8, PlayerInputSnapshot>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub staged: BTreeMap<u8, FrameKeys>,
}
