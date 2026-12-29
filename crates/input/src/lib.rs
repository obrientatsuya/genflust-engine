//! Input por tick (ENGINE_VISION2 §2.3/§3.6) e por jogador (ENG-12-04):
//! estado normalizado, transições `pressed`/`released` válidas só no frame da
//! mudança e eixos -1/0/1. Jogador 0 é o local/legado (`input.down("x")`);
//! consultas `*_for(player, ...)` atendem rollback/rede.
//!
//! O backend (janela/replay) enfileira eventos; a fronteira do tick aplica a
//! fila e limpa as transições do frame anterior. Consultas são puras (R9).

mod frame;
mod player;

use std::collections::{BTreeMap, BTreeSet};

use api::InputSource;

pub use frame::{FrameKeys, InputSnapshot, PlayerInputEvent, PlayerInputSnapshot};
use player::PlayerInput;

/// Transição de uma tecla no frame em que foi aplicada (contrato de replay).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputEvent {
    pub frame: u64,
    pub key: String,
    pub down: bool,
}

#[derive(Debug, Default, Clone)]
pub struct InputState {
    players: BTreeMap<u8, PlayerInput>,
    /// Próximo tick a iniciar; anota o frame dos eventos gravados.
    frame: u64,
    /// Captura opt-in legada (jogador local/0).
    recorded: Option<Vec<InputEvent>>,
    /// Captura opt-in multi-jogador.
    recorded_players: Option<Vec<PlayerInputEvent>>,
    /// Ação → teclas físicas; ação tem precedência sobre tecla de mesmo nome.
    bindings: BTreeMap<String, Vec<String>>,
    /// Frames já decididos pelo rollback/rede para o próximo `begin_frame`.
    staged: BTreeMap<u8, FrameKeys>,
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Estado com ações configuradas (ex.: `jump = ["space", "z"]`).
    pub fn with_bindings(bindings: BTreeMap<String, Vec<String>>) -> Self {
        Self {
            bindings,
            ..Self::default()
        }
    }

    /// Fecha o frame anterior e aplica frames staged (rollback) ou pendentes.
    pub fn begin_frame(&mut self) {
        let staged = std::mem::take(&mut self.staged);
        let applied: BTreeSet<u8> = staged.keys().copied().collect();
        for (player, frame) in staged {
            let state = self.players.entry(player).or_default();
            state.down = frame.held.into_iter().collect();
            state.pressed = frame.pressed.into_iter().collect();
            state.released = frame.released.into_iter().collect();
            state.pending.clear();
        }
        for (id, player) in self.players.iter_mut() {
            if !applied.contains(id) {
                player.begin_frame();
            }
        }
        self.frame = self.frame.saturating_add(1);
    }

    /// Calcula o frame do próximo tick para o jogador local a partir do estado
    /// atual + fila pendente, consumindo essa fila (sem aplicar ainda o down;
    /// o `stage_frame` + `begin_frame` aplicam o frame exato).
    pub fn take_next_frame(&mut self, player: u8) -> FrameKeys {
        let mut p = self.players.get(&player).cloned().unwrap_or_default();
        let mut pressed = BTreeSet::new();
        let mut released = BTreeSet::new();
        let mut pending = std::mem::take(&mut p.pending);
        for (key, down) in pending.drain(..) {
            if down {
                if p.down.insert(key.clone()) {
                    pressed.insert(key);
                }
            } else if p.down.remove(&key) {
                released.insert(key);
            }
        }
        if let Some(actual) = self.players.get_mut(&player) {
            actual.pending.clear();
        }
        FrameKeys {
            held: p.down.into_iter().collect(),
            pressed: pressed.into_iter().collect(),
            released: released.into_iter().collect(),
        }
    }

    /// Stage do frame exato para o próximo tick (rollback/rede).
    pub fn stage_frame(&mut self, player: u8, frame: FrameKeys) {
        self.staged.insert(player, frame);
    }

    pub fn staged_len(&self) -> usize {
        self.staged.len()
    }

    /// Evento local/legado para o jogador 0 (equivalente a `queue_for(0, ...)`).
    pub fn queue(&mut self, key: &str, down: bool) {
        self.queue_for(0, key, down);
    }

    /// Evento para a próxima fronteira do tick de um jogador específico.
    pub fn queue_for(&mut self, player: u8, key: &str, down: bool) {
        self.players.entry(player).or_default().queue(key, down);
        if player == 0
            && let Some(recorded) = self.recorded.as_mut()
        {
            recorded.push(InputEvent {
                frame: self.frame,
                key: key.to_string(),
                down,
            });
        }
        if let Some(recorded) = self.recorded_players.as_mut() {
            recorded.push(PlayerInputEvent {
                frame: self.frame,
                player,
                key: key.to_string(),
                down,
            });
        }
    }

    /// Aplica um evento imediatamente (backend já na fronteira do tick).
    pub fn set_down(&mut self, key: &str, down: bool) {
        self.set_down_for(0, key, down);
    }

    pub fn set_down_for(&mut self, player: u8, key: &str, down: bool) {
        self.players.entry(player).or_default().set_down(key, down);
    }

    /// Começa a capturar transições para replay (idempotente).
    pub fn start_recording(&mut self) {
        self.recorded = Some(Vec::new());
        self.recorded_players = Some(Vec::new());
    }

    pub fn stop_recording(&mut self) {
        self.recorded = None;
        self.recorded_players = None;
    }

    pub fn drain_recorded(&mut self) -> Vec<InputEvent> {
        self.recorded
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    pub fn drain_recorded_players(&mut self) -> Vec<PlayerInputEvent> {
        self.recorded_players
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    pub fn frame(&self) -> u64 {
        self.frame
    }

    /// Snapshot mínimo legado (jogador 0): teclas pressionadas + contador.
    pub fn snapshot_state(&self) -> (Vec<String>, u64) {
        let keys = self
            .players
            .get(&0)
            .map(|p| p.down.iter().cloned().collect())
            .unwrap_or_default();
        (keys, self.frame)
    }

    /// Restaura o snapshot legado (jogador 0), limpando os demais.
    pub fn restore_state(&mut self, keys: &[String], frame: u64) {
        self.clear();
        let mut p = PlayerInput::default();
        for key in keys {
            p.down.insert(key.clone());
        }
        self.players.insert(0, p);
        self.frame = frame;
    }

    /// Snapshot completo (todas as transições/filas por jogador).
    pub fn full_snapshot(&self) -> InputSnapshot {
        InputSnapshot {
            frame: self.frame,
            players: self
                .players
                .iter()
                .map(|(id, p)| (*id, p.snapshot()))
                .collect(),
            staged: self.staged.clone(),
        }
    }

    /// Restaura o snapshot completo, preservando bindings e captura.
    pub fn restore_full(&mut self, snapshot: &InputSnapshot) {
        self.players.clear();
        for (id, p) in &snapshot.players {
            self.players.insert(*id, PlayerInput::from_snapshot(p));
        }
        self.staged = snapshot.staged.clone();
        self.frame = snapshot.frame;
    }

    pub fn clear(&mut self) {
        for player in self.players.values_mut() {
            player.clear();
        }
        self.staged.clear();
    }

    /// Solta todas as teclas do jogador 0 na próxima fronteira.
    pub fn release_all(&mut self) {
        let keys: Vec<String> = self
            .players
            .get(&0)
            .map(|p| p.down.iter().cloned().collect())
            .unwrap_or_default();
        for key in keys {
            self.queue(&key, false);
        }
    }

    pub fn down_for(&self, player: u8, name: &str) -> bool {
        let Some(p) = self.players.get(&player) else {
            return false;
        };
        if let Some(keys) = self.bindings.get(name) {
            keys.iter().any(|key| p.down.contains(key))
        } else {
            p.down.contains(name)
        }
    }

    pub fn pressed_for(&self, player: u8, name: &str) -> bool {
        let Some(p) = self.players.get(&player) else {
            return false;
        };
        if let Some(keys) = self.bindings.get(name) {
            keys.iter().any(|key| p.pressed.contains(key))
        } else {
            p.pressed.contains(name)
        }
    }

    pub fn released_for(&self, player: u8, name: &str) -> bool {
        let Some(p) = self.players.get(&player) else {
            return false;
        };
        if let Some(keys) = self.bindings.get(name) {
            keys.iter().any(|key| p.released.contains(key))
        } else {
            p.released.contains(name)
        }
    }

    pub fn axis_for(&self, player: u8, neg: &str, pos: &str) -> f32 {
        f32::from(self.down_for(player, pos) as u8) - f32::from(self.down_for(player, neg) as u8)
    }
}

impl InputSource for InputState {
    fn down(&self, name: &str) -> bool {
        self.down_for(0, name)
    }

    fn pressed(&self, name: &str) -> bool {
        self.pressed_for(0, name)
    }

    fn released(&self, name: &str) -> bool {
        self.released_for(0, name)
    }

    fn axis(&self, neg: &str, pos: &str) -> f32 {
        self.axis_for(0, neg, pos)
    }
}

#[cfg(test)]
mod tests;
