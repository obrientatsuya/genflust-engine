//! Sessão P2P determinística (ENG-12-10): coordenação/shadow, heartbeat,
//! takeover, checksum integral, resync por snapshot chunked e rollback.
//! O `SessionCore` não possui socket: recebe/entrega `NetMessage`; o app/plugin
//! transporta. Testes dirigem o núcleo sem sleeps.

use std::collections::BTreeMap;

use crate::player_frame::PlayerFrame;
use crate::rollback::RollbackSession;
use crate::rollback_types::RollbackState;
use crate::session_config::validate_config as check_config;
pub use crate::session_config::{
    SessionConfig, SessionError, initial_token, validate_config, validate_handshake,
};
use crate::session_snapshot::{SnapshotChunkMeta, SnapshotCollector};
use crate::wire::NetMessage;

#[path = "session_failover.rs"]
mod failover;

#[path = "session_handle.rs"]
mod handling;

#[derive(Debug, Clone)]
struct PeerState {
    connected: bool,
    last_seen_tick: u64,
}

pub struct SessionCore<S: RollbackState<Input = PlayerFrame>> {
    config: SessionConfig,
    rollback: RollbackSession<S>,
    peers: BTreeMap<u8, PeerState>,
    coordinator: u8,
    shadow: u8,
    token: u32,
    outbox: Vec<(u8, NetMessage)>,
    snapshots: SnapshotCollector,
    next_snapshot_id: u32,
    pub rollback_count: u64,
    pub divergence_count: u64,
    pub resync_count: u64,
    pub failover_count: u64,
}

impl<S: RollbackState<Input = PlayerFrame>> SessionCore<S> {
    pub fn new(config: SessionConfig, initial: S) -> Result<Self, SessionError> {
        check_config(&config)?;
        let coordinator = 0;
        let shadow = if config.players > 1 { 1 } else { 0 };
        let mut peers = BTreeMap::new();
        for id in 0..config.players {
            if id != config.local_id {
                peers.insert(
                    id,
                    PeerState {
                        connected: true,
                        last_seen_tick: 0,
                    },
                );
            }
        }
        let token = initial_token(&config.room_id);
        let rollback = RollbackSession::new(initial, config.players, config.rollback_window);
        Ok(Self {
            config,
            rollback,
            peers,
            coordinator,
            shadow,
            token,
            outbox: Vec::new(),
            snapshots: SnapshotCollector::new(),
            next_snapshot_id: 1,
            rollback_count: 0,
            divergence_count: 0,
            resync_count: 0,
            failover_count: 0,
        })
    }

    pub fn config(&self) -> &SessionConfig {
        &self.config
    }
    pub fn coordinator(&self) -> u8 {
        self.coordinator
    }
    pub fn shadow(&self) -> u8 {
        self.shadow
    }
    pub fn token(&self) -> u32 {
        self.token
    }
    pub fn current_tick(&self) -> u64 {
        self.rollback.current_tick()
    }
    pub fn sim(&self) -> &S {
        self.rollback.sim()
    }
    pub fn sim_mut(&mut self) -> &mut S {
        self.rollback.sim_mut()
    }
    pub fn rollback(&self) -> &RollbackSession<S> {
        &self.rollback
    }
    pub fn is_coordinator(&self) -> bool {
        self.coordinator == self.config.local_id
    }

    pub fn disconnect(&mut self, player: u8) -> Result<(), SessionError> {
        self.peer_mut(player)?.connected = false;
        Ok(())
    }
    pub fn connect(&mut self, player: u8) -> Result<(), SessionError> {
        self.peer_mut(player)?.connected = true;
        Ok(())
    }
    pub fn drain_outbox(&mut self) -> Vec<(u8, NetMessage)> {
        std::mem::take(&mut self.outbox)
    }
    pub fn snapshots_pending(&self) -> bool {
        false
    }
    pub fn clear_pending_snapshots(&mut self) {
        self.snapshots.clear();
    }

    /// Executa um tick local: avança rollback, envia inputs, checksum,
    /// heartbeat e detecta timeout do coordenador (shadow assume). Retorna o
    /// tick antigo cujos inputs foram enviados.
    pub fn tick(&mut self, local_inputs: Vec<(u8, PlayerFrame)>) -> Result<u64, SessionError> {
        let sent_tick = self.rollback.current_tick();
        let frames = local_inputs.clone();
        self.rollback.advance(local_inputs)?;
        let current = self.rollback.current_tick();
        for (player, frame) in frames {
            if player != self.config.local_id {
                return Err(SessionError::InvalidSender {
                    from: self.config.local_id,
                    expected: player,
                });
            }
            let msg = NetMessage::Input {
                tick: sent_tick,
                player,
                data: frame.encode(),
            };
            self.broadcast(msg, None);
        }
        let lag = self.config.rollback_window as u64;
        if current > lag {
            let check_tick = current - lag;
            if check_tick.is_multiple_of(self.config.checksum_interval)
                && let Some(hash) = self.rollback.checksum_at(check_tick)
            {
                self.broadcast(
                    NetMessage::Checksum {
                        tick: check_tick,
                        hash,
                    },
                    None,
                );
            }
        }
        if current.is_multiple_of(self.config.heartbeat_interval) {
            self.broadcast(NetMessage::Heartbeat { tick: current }, None);
        }
        self.check_coordinator_timeout(current)?;
        self.rollback_count = self.rollback.rollback_count;
        Ok(sent_tick)
    }

    fn peer_mut(&mut self, player: u8) -> Result<&mut PeerState, SessionError> {
        self.peers
            .get_mut(&player)
            .ok_or(SessionError::InvalidPeer(player))
    }

    fn broadcast(&mut self, msg: NetMessage, except: Option<u8>) {
        for id in self.connected_ids() {
            if id != self.config.local_id && Some(id) != except {
                self.outbox.push((id, msg.clone()));
            }
        }
    }

    fn send_to(&mut self, to: u8, msg: NetMessage) {
        if to != self.config.local_id {
            self.outbox.push((to, msg));
        }
    }
}
