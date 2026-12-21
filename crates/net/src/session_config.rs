//! Configuração, erros e handshake da sessão P2P (ENG-12-10).

use crate::rollback_types::RollbackError;
use crate::wire::{Handshake, PROTOCOL_VERSION};

const MAX_PLAYERS: u8 = 16;

#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub room_id: [u8; 32],
    pub local_id: u8,
    pub players: u8,
    pub seed: u64,
    pub code_hash: u64,
    pub assets_hash: u64,
    pub rollback_window: usize,
    pub checksum_interval: u64,
    pub heartbeat_interval: u64,
    pub timeout_ticks: u64,
}

impl SessionConfig {
    pub fn new(room_id: [u8; 32], local_id: u8, players: u8, seed: u64) -> Self {
        Self {
            room_id,
            local_id,
            players,
            seed,
            code_hash: 0,
            assets_hash: 0,
            rollback_window: 8,
            checksum_interval: 10,
            heartbeat_interval: 2,
            timeout_ticks: 8,
        }
    }

    pub fn handshake(&self) -> Handshake {
        Handshake {
            version: PROTOCOL_VERSION,
            room_id: self.room_id,
            player: self.local_id,
            seed: self.seed,
            players: self.players,
            code_hash: self.code_hash,
            assets_hash: self.assets_hash,
            math_backend: crate::wire::MathBackend::current() as u8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    InvalidConfig(String),
    InvalidSender { from: u8, expected: u8 },
    InvalidPeer(u8),
    Handshake(String),
    Snapshot(String),
    SnapshotTooLarge,
    Rollback(String),
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SessionError {}

impl From<RollbackError> for SessionError {
    fn from(value: RollbackError) -> Self {
        Self::Rollback(value.to_string())
    }
}

/// Valida handshake antes de jogar; divergência de versão/sala/mundo/math é
/// erro com correção (nunca aceita silenciosamente).
pub fn validate_handshake(local: &Handshake, remote: &Handshake) -> Result<(), SessionError> {
    if remote.version != PROTOCOL_VERSION {
        return Err(SessionError::Handshake(format!(
            "versão de protocolo {} (esperado {PROTOCOL_VERSION})",
            remote.version
        )));
    }
    if remote.version != local.version
        || remote.room_id != local.room_id
        || remote.players != local.players
        || remote.code_hash != local.code_hash
        || remote.assets_hash != local.assets_hash
        || remote.math_backend != local.math_backend
        || remote.seed != local.seed
    {
        return Err(SessionError::Handshake(
            "sala/código/assets/seed/backend math divergem".into(),
        ));
    }
    if remote.player == local.player {
        return Err(SessionError::Handshake("player id duplicado".into()));
    }
    Ok(())
}

pub fn validate_config(config: &SessionConfig) -> Result<(), SessionError> {
    if config.players == 0 || config.players > MAX_PLAYERS || config.local_id >= config.players {
        return Err(SessionError::InvalidConfig(
            "players/local_id inválido".into(),
        ));
    }
    if config.rollback_window == 0
        || config.checksum_interval == 0
        || config.heartbeat_interval == 0
        || config.timeout_ticks == 0
    {
        return Err(SessionError::InvalidConfig(
            "intervalos/janela não podem ser zero".into(),
        ));
    }
    Ok(())
}

pub fn initial_token(room_id: &[u8; 32]) -> u32 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for b in room_id {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    (hash as u32) ^ (hash >> 32) as u32
}
