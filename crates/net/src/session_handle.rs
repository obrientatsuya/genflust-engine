//! Processamento de mensagens da sess?o (ENG-12-10).

use super::*;

impl<S: RollbackState<Input = PlayerFrame>> SessionCore<S> {
    pub fn handle(&mut self, from: u8, msg: NetMessage) -> Result<(), SessionError> {
        if from == self.config.local_id || from >= self.config.players {
            return Err(SessionError::InvalidPeer(from));
        }
        let now = self.rollback.current_tick();
        if let Some(peer) = self.peers.get_mut(&from) {
            peer.last_seen_tick = now;
        }
        match msg {
            NetMessage::Input { tick, player, data } => {
                if player != from {
                    return Err(SessionError::InvalidSender {
                        from,
                        expected: player,
                    });
                }
                let frame = PlayerFrame::decode(&data)?;
                self.rollback.receive_remote_input(player, tick, frame);
                self.rollback.process_rollbacks()?;
                self.rollback_count = self.rollback.rollback_count;
            }
            NetMessage::Checksum { tick, hash } => {
                if let Some(local) = self.rollback.checksum_at(tick)
                    && local != hash
                {
                    self.divergence_count += 1;
                    if self.is_coordinator() {
                        self.queue_snapshot_to(from)?;
                    } else {
                        let coord = self.coordinator;
                        self.send_to(coord, NetMessage::ResyncRequest { tick: now });
                    }
                }
            }
            NetMessage::ResyncRequest { tick: _ } => {
                if self.is_coordinator() {
                    self.queue_snapshot_to(from)?;
                }
            }
            NetMessage::SnapshotChunk {
                snapshot_id,
                seq,
                total,
                tick,
                expected_hash,
                bytes,
            } => {
                self.handle_chunk(
                    from,
                    SnapshotChunkMeta {
                        snapshot_id,
                        seq,
                        total,
                        tick,
                        expected_hash,
                    },
                    bytes,
                )?;
            }
            NetMessage::SnapshotAck { .. } => {}
            NetMessage::Heartbeat { .. } | NetMessage::Ping { .. } | NetMessage::Pong { .. } => {}
            NetMessage::Takeover {
                state_hash,
                token,
                coordinator,
                shadow,
                ..
            } => {
                self.handle_takeover(from, state_hash, token, coordinator, shadow)?;
            }
            NetMessage::Hello(remote) => {
                validate_handshake(&self.config.handshake(), &remote)?;
                if self.is_coordinator() {
                    let msg = NetMessage::Welcome {
                        coordinator: self.config.local_id,
                        tick: self.rollback.current_tick(),
                        token: self.token,
                    };
                    self.send_to(from, msg);
                }
            }
            NetMessage::Welcome { .. } => {}
        }
        Ok(())
    }

    pub(super) fn handle_chunk(
        &mut self,
        from: u8,
        meta: SnapshotChunkMeta,
        bytes: Vec<u8>,
    ) -> Result<(), SessionError> {
        let Some(assembled) = self.snapshots.push(from, meta, bytes)? else {
            return Ok(());
        };
        let restored = S::restore(&assembled.bytes)
            .map_err(|e| SessionError::Snapshot(format!("restore inválido: {e}")))?;
        if restored.checksum() != assembled.expected_hash {
            return Err(SessionError::Snapshot(
                "checksum do snapshot não confere".into(),
            ));
        }
        self.rollback
            .resync_from(assembled.tick, &assembled.bytes)?;
        self.resync_count += 1;
        self.broadcast(
            NetMessage::SnapshotAck {
                snapshot_id: assembled.snapshot_id,
                tick: assembled.tick,
                hash: assembled.expected_hash,
            },
            None,
        );
        let _ = assembled.from;
        Ok(())
    }
}
