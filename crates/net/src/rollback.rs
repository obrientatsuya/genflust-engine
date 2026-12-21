//! Rollback determinístico genérico (adaptado de pixm-net/rollback, ENG-12-07):
//! snapshot completo no início do tick, predição (estado segurado; sem repetir
//! bordas), correção de input atrasado por restauração + re-simulação.

use std::collections::{BTreeMap, BTreeSet};

pub use crate::player_frame::PlayerFrame;
use crate::rollback_buffer::{FrameSnapshot, SnapshotBuffer};
pub use crate::rollback_types::{RollbackError, RollbackState};

#[derive(Debug, Clone)]
struct LoggedInput<I> {
    input: I,
    confirmed: bool,
}

pub struct RollbackSession<S: RollbackState> {
    sim: S,
    snapshots: SnapshotBuffer,
    state_hashes: BTreeMap<u64, u64>,
    input_log: BTreeMap<u64, BTreeMap<u8, LoggedInput<S::Input>>>,
    early: BTreeMap<(u64, u8), S::Input>,
    last_confirmed: BTreeMap<u8, S::Input>,
    early_confirmed: BTreeSet<(u64, u8)>,
    current_tick: u64,
    player_count: u8,
    max_window: usize,
    pending_target: Option<u64>,
    pub rollback_count: u64,
    pub last_rollback_ticks: u64,
}

impl<S: RollbackState> RollbackSession<S> {
    pub fn new(initial: S, player_count: u8, max_window: usize) -> Self {
        let initial_hash = initial.checksum();
        let mut state_hashes = BTreeMap::new();
        state_hashes.insert(0, initial_hash);
        Self {
            sim: initial,
            snapshots: SnapshotBuffer::new(max_window),
            state_hashes,
            input_log: BTreeMap::new(),
            early: BTreeMap::new(),
            last_confirmed: BTreeMap::new(),
            early_confirmed: BTreeSet::new(),
            current_tick: 0,
            player_count,
            max_window: max_window.max(1),
            pending_target: None,
            rollback_count: 0,
            last_rollback_ticks: 0,
        }
    }

    pub fn current_tick(&self) -> u64 {
        self.current_tick
    }

    pub fn sim(&self) -> &S {
        &self.sim
    }

    pub fn sim_mut(&mut self) -> &mut S {
        &mut self.sim
    }

    pub fn checksum(&self) -> u64 {
        self.sim.checksum()
    }

    /// Checksum do estado ao final do tick `tick` (hist?rico limitado).
    pub fn checksum_at(&self, tick: u64) -> Option<u64> {
        self.state_hashes.get(&tick).copied()
    }

    pub fn snapshot_bytes(&self) -> Vec<u8> {
        self.sim.snapshot()
    }

    /// Avança um tick com os inputs locais confirmados (pode ter >1 jogador
    /// local em testes). Preenche jogadores ausentes com predição.
    pub fn advance(&mut self, local_inputs: Vec<(u8, S::Input)>) -> Result<(), RollbackError> {
        let tick = self.current_tick;
        let bytes = self.sim.snapshot();
        self.snapshots.push(FrameSnapshot {
            tick,
            bytes,
            checksum: self.sim.checksum(),
        });
        let entry = self.input_log.entry(tick).or_default();
        for (player, input) in local_inputs {
            if player >= self.player_count {
                return Err(RollbackError::InvalidInput(format!(
                    "player {player} inválido"
                )));
            }
            entry.insert(
                player,
                LoggedInput {
                    input: input.clone(),
                    confirmed: true,
                },
            );
            self.last_confirmed.insert(player, input);
        }
        // Inputs remotos que chegaram adiantados para este tick.
        let early_keys: Vec<(u64, u8)> = self
            .early
            .keys()
            .filter(|(t, _)| *t == tick)
            .copied()
            .collect();
        for key in early_keys {
            if let Some(input) = self.early.remove(&key) {
                entry.insert(
                    key.1,
                    LoggedInput {
                        input: input.clone(),
                        confirmed: true,
                    },
                );
                self.last_confirmed.insert(key.1, input);
            }
        }
        for player in 0..self.player_count {
            if let std::collections::btree_map::Entry::Vacant(slot) = entry.entry(player) {
                let predicted = S::predict(self.last_confirmed.get(&player));
                slot.insert(LoggedInput {
                    input: predicted,
                    confirmed: false,
                });
            }
        }
        let inputs: Vec<(u8, S::Input)> = entry
            .iter()
            .map(|(p, logged)| (*p, logged.input.clone()))
            .collect();
        self.sim.step(&inputs).map_err(RollbackError::Snapshot)?;
        self.current_tick += 1;
        self.state_hashes
            .insert(self.current_tick, self.sim.checksum());
        self.prune();
        Ok(())
    }

    /// Recebe input confirmado de um peer. Input de tick passado divergente
    /// agenda rollback; igual apenas confirma.
    pub fn receive_remote_input(&mut self, player: u8, tick: u64, input: S::Input) {
        if tick >= self.current_tick {
            self.early.insert((tick, player), input.clone());
            self.early_confirmed.insert((tick, player));
            return;
        }
        let Some(tick_log) = self.input_log.get_mut(&tick) else {
            self.pending_target = Some(self.pending_target.map_or(tick, |t| t.min(tick)));
            return;
        };
        let replace = match tick_log.get(&player) {
            Some(logged) if logged.input == input => {
                if let Some(logged) = tick_log.get_mut(&player) {
                    logged.confirmed = true;
                }
                false
            }
            _ => true,
        };
        if replace {
            tick_log.insert(
                player,
                LoggedInput {
                    input,
                    confirmed: true,
                },
            );
            self.pending_target = Some(self.pending_target.map_or(tick, |t| t.min(tick)));
        }
    }

    /// Aplica rollback pendente restaurando o snapshot mais antigo divergente e
    /// re-simulando até o tick atual. Devolve ticks re-simulados (0 = nada).
    pub fn process_rollbacks(&mut self) -> Result<u64, RollbackError> {
        let Some(target) = self.pending_target.take() else {
            return Ok(0);
        };
        let Some(snapshot) = self.snapshots.get(target).cloned() else {
            return Err(RollbackError::Horizon { tick: target });
        };
        self.sim = S::restore(&snapshot.bytes).map_err(RollbackError::Snapshot)?;
        let end = self.current_tick;
        // Reconstrói a predição a partir dos confirmados anteriores ao alvo.
        let mut last_confirmed = BTreeMap::new();
        for (&tick, log) in self.input_log.range(..target) {
            let _ = tick;
            for (player, logged) in log {
                if logged.confirmed {
                    last_confirmed.insert(*player, logged.input.clone());
                }
            }
        }
        self.last_confirmed = last_confirmed;
        self.state_hashes.insert(target, self.sim.checksum());
        self.state_hashes.retain(|tick, _| *tick <= end);
        for tick in target..end {
            if tick > target {
                let bytes = self.sim.snapshot();
                self.snapshots.push(FrameSnapshot {
                    tick,
                    bytes,
                    checksum: self.sim.checksum(),
                });
            }
            let mut inputs: Vec<(u8, S::Input)> = Vec::with_capacity(self.player_count as usize);
            for player in 0..self.player_count {
                let (input, confirmed) = {
                    let log = self.input_log.entry(tick).or_default();
                    match log.get(&player) {
                        Some(logged) if logged.confirmed => (logged.input.clone(), true),
                        _ => {
                            let predicted = S::predict(self.last_confirmed.get(&player));
                            log.insert(
                                player,
                                LoggedInput {
                                    input: predicted.clone(),
                                    confirmed: false,
                                },
                            );
                            (predicted, false)
                        }
                    }
                };
                if confirmed {
                    self.last_confirmed.insert(player, input.clone());
                }
                inputs.push((player, input));
            }
            self.sim.step(&inputs).map_err(RollbackError::Snapshot)?;
            self.state_hashes.insert(tick + 1, self.sim.checksum());
        }
        self.rollback_count += 1;
        self.last_rollback_ticks = end.saturating_sub(target);
        Ok(self.last_rollback_ticks)
    }

    /// Substitui o estado por um snapshot validado recebido em resync.
    pub fn resync_from(&mut self, tick: u64, bytes: &[u8]) -> Result<(), RollbackError> {
        let restored = S::restore(bytes).map_err(RollbackError::Snapshot)?;
        let restored_hash = restored.checksum();
        self.sim = restored;
        self.current_tick = tick;
        self.state_hashes.clear();
        self.state_hashes.insert(tick, restored_hash);
        self.input_log.clear();
        self.early.clear();
        self.last_confirmed.clear();
        self.early_confirmed.clear();
        self.snapshots.clear();
        self.pending_target = None;
        let start = self.sim.snapshot();
        self.snapshots.push(FrameSnapshot {
            tick,
            bytes: start,
            checksum: self.sim.checksum(),
        });
        Ok(())
    }

    /// Entradas confirmadas que já chegaram para ticks futuros/próximo tick.
    pub fn take_ready_remote(&mut self, tick: u64) -> Vec<(u8, S::Input)> {
        let keys: Vec<(u64, u8)> = self
            .early
            .keys()
            .filter(|(t, _)| *t == tick)
            .copied()
            .collect();
        let mut out = Vec::new();
        for key in keys {
            if let Some(input) = self.early.remove(&key) {
                self.early_confirmed.remove(&key);
                out.push((key.1, input));
            }
        }
        out
    }

    fn prune(&mut self) {
        let keep_from = self.current_tick.saturating_sub(self.max_window as u64);
        self.input_log.retain(|tick, _| *tick >= keep_from);
        self.early.retain(|(tick, _), _| *tick >= keep_from);
        self.early_confirmed.retain(|(tick, _)| *tick >= keep_from);
        let hash_keep = self.current_tick.saturating_sub(self.max_window as u64 + 4);
        self.state_hashes.retain(|tick, _| *tick >= hash_keep);
    }
}
