//! Failover/elei??o e envio de snapshots da sess?o (ENG-12-10).

use crate::player_frame::PlayerFrame;
use crate::rollback_types::RollbackState;
use crate::session_config::SessionError;
use crate::wire::{MAX_CHUNK_BYTES, MAX_SNAPSHOT_BYTES, NetMessage};

use super::SessionCore;

impl<S: RollbackState<Input = PlayerFrame>> SessionCore<S> {
    pub(super) fn handle_takeover(
        &mut self,
        from: u8,
        state_hash: u64,
        token: u32,
        coordinator: u8,
        shadow: u8,
    ) -> Result<(), SessionError> {
        if from != self.shadow || token != self.token.wrapping_add(1) || coordinator != from {
            return Err(SessionError::Handshake("takeover inválido".into()));
        }
        if shadow >= self.config.players {
            return Err(SessionError::Handshake("shadow inválido".into()));
        }
        self.coordinator = coordinator;
        self.shadow = shadow;
        self.token = token;
        self.failover_count += 1;
        if state_hash != self.rollback.checksum() {
            self.send_to(
                coordinator,
                NetMessage::ResyncRequest {
                    tick: self.rollback.current_tick(),
                },
            );
        }
        Ok(())
    }

    pub(super) fn check_coordinator_timeout(&mut self, current: u64) -> Result<(), SessionError> {
        let coord = self.coordinator;
        if coord == self.config.local_id {
            return Ok(());
        }
        let Some(peer) = self.peers.get(&coord) else {
            return Ok(());
        };
        if current.saturating_sub(peer.last_seen_tick) < self.config.timeout_ticks
            || self.config.local_id != self.shadow
        {
            return Ok(());
        }
        let old_coord = self.coordinator;
        let new_coord = self.config.local_id;
        let new_shadow = self
            .connected_ids()
            .into_iter()
            .filter(|id| *id != new_coord && *id != old_coord)
            .min()
            .unwrap_or(new_coord);
        self.coordinator = new_coord;
        self.shadow = new_shadow;
        self.token = self.token.wrapping_add(1);
        self.failover_count += 1;
        let state_hash = self.rollback.checksum();
        self.broadcast(
            NetMessage::Takeover {
                from_tick: current,
                state_hash,
                token: self.token,
                coordinator: new_coord,
                shadow: new_shadow,
            },
            None,
        );
        for id in self.connected_ids() {
            if id != self.config.local_id {
                self.queue_snapshot_to(id)?;
            }
        }
        Ok(())
    }

    pub(super) fn queue_snapshot_to(&mut self, to: u8) -> Result<(), SessionError> {
        let bytes = self.rollback.snapshot_bytes();
        if bytes.len() > MAX_SNAPSHOT_BYTES {
            return Err(SessionError::SnapshotTooLarge);
        }
        let chunks: Vec<&[u8]> = bytes.chunks(MAX_CHUNK_BYTES).collect();
        if chunks.len() > 256 {
            return Err(SessionError::SnapshotTooLarge);
        }
        let id = self.next_snapshot_id;
        self.next_snapshot_id = self.next_snapshot_id.wrapping_add(1).max(1);
        let total = chunks.len() as u16;
        let tick = self.rollback.current_tick();
        let hash = self.rollback.checksum();
        for (seq, part) in chunks.into_iter().enumerate() {
            self.send_to(
                to,
                NetMessage::SnapshotChunk {
                    snapshot_id: id,
                    seq: seq as u16,
                    total,
                    tick,
                    expected_hash: hash,
                    bytes: part.to_vec(),
                },
            );
        }
        Ok(())
    }

    pub(super) fn connected_ids(&self) -> Vec<u8> {
        let mut ids = vec![self.config.local_id];
        for (id, peer) in &self.peers {
            if peer.connected {
                ids.push(*id);
            }
        }
        ids.sort_unstable();
        ids
    }
}
