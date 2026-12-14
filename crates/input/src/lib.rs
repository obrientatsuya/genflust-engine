//! Input por tick (ENGINE_VISION2 §2.3/§3.6): estado normalizado, transições
//! `pressed`/`released` válidas só no frame da mudança e eixos -1/0/1.
//!
//! O backend (janela/replay) enfileira eventos; a fronteira do tick aplica a
//! fila e limpa as transições do frame anterior. Consultas são puras (R9).

use std::collections::{BTreeMap, BTreeSet};

use api::InputSource;

/// Transição de uma tecla no frame em que foi aplicada (contrato de replay).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputEvent {
    pub frame: u64,
    pub key: String,
    pub down: bool,
}

#[derive(Debug, Default, Clone)]
pub struct InputState {
    down: BTreeSet<String>,
    pressed: BTreeSet<String>,
    released: BTreeSet<String>,
    /// Próximo tick a iniciar; anota o frame dos eventos gravados.
    frame: u64,
    /// Captura opt-in; a escrita em JSONL/TOON fica no `app`.
    recorded: Option<Vec<InputEvent>>,
    /// Ação → teclas físicas; ação tem precedência sobre tecla de mesmo nome.
    bindings: BTreeMap<String, Vec<String>>,
    /// Eventos coletados pelo backend para a próxima fronteira.
    pending: Vec<(String, bool)>,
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

    /// Fecha o frame anterior e aplica os eventos pendentes.
    pub fn begin_frame(&mut self) {
        self.pressed.clear();
        self.released.clear();
        let mut pending = std::mem::take(&mut self.pending);
        for (key, down) in pending.drain(..) {
            self.apply(&key, down);
        }
        self.pending = pending; // preserva a capacidade entre frames
        self.frame = self.frame.saturating_add(1);
    }

    /// Evento para a próxima fronteira; não altera o estado atual.
    pub fn queue(&mut self, key: &str, down: bool) {
        if let Some(recorded) = self.recorded.as_mut() {
            recorded.push(InputEvent {
                frame: self.frame,
                key: key.to_string(),
                down,
            });
        }
        self.pending.push((key.to_string(), down));
    }

    /// Aplica um evento imediatamente (backend já na fronteira do tick).
    pub fn set_down(&mut self, key: &str, down: bool) {
        self.apply(key, down);
    }

    /// Começa a capturar transições para replay (idempotente).
    pub fn start_recording(&mut self) {
        self.recorded = Some(Vec::new());
    }

    pub fn stop_recording(&mut self) {
        self.recorded = None;
    }

    /// Retira os eventos capturados desde a última chamada.
    pub fn drain_recorded(&mut self) -> Vec<InputEvent> {
        self.recorded
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    pub fn frame(&self) -> u64 {
        self.frame
    }

    /// Estado mínimo para snapshot/rewind: teclas pressionadas + contador.
    pub fn snapshot_state(&self) -> (Vec<String>, u64) {
        (self.down.iter().cloned().collect(), self.frame)
    }

    /// Restaura teclas pressionadas e contador sem transições pendentes.
    pub fn restore_state(&mut self, keys: &[String], frame: u64) {
        self.clear();
        for key in keys {
            self.down.insert(key.clone());
        }
        self.frame = frame;
    }

    pub fn clear(&mut self) {
        self.down.clear();
        self.pressed.clear();
        self.released.clear();
        self.pending.clear();
    }

    /// Solta todas as teclas na próxima fronteira, registrando para replay.
    /// Foco perdido/ocluído usa esta via para que a gravação continue fiel.
    pub fn release_all(&mut self) {
        let keys: Vec<String> = self.down.iter().cloned().collect();
        for key in keys {
            self.queue(&key, false);
        }
    }

    fn apply(&mut self, key: &str, down: bool) {
        if down {
            if self.down.insert(key.to_string()) {
                self.pressed.insert(key.to_string());
            }
        } else if self.down.remove(key) {
            self.released.insert(key.to_string());
        }
    }
}

impl InputSource for InputState {
    fn down(&self, name: &str) -> bool {
        if let Some(keys) = self.bindings.get(name) {
            keys.iter().any(|key| self.down.contains(key))
        } else {
            self.down.contains(name)
        }
    }

    fn pressed(&self, name: &str) -> bool {
        if let Some(keys) = self.bindings.get(name) {
            keys.iter().any(|key| self.pressed.contains(key))
        } else {
            self.pressed.contains(name)
        }
    }

    fn released(&self, name: &str) -> bool {
        if let Some(keys) = self.bindings.get(name) {
            keys.iter().any(|key| self.released.contains(key))
        } else {
            self.released.contains(name)
        }
    }

    fn axis(&self, neg: &str, pos: &str) -> f32 {
        f32::from(self.down(pos) as u8) - f32::from(self.down(neg) as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::InputState;
    use api::InputSource;

    #[test]
    fn transitions_live_for_one_frame() {
        let mut input = InputState::new();
        input.begin_frame();
        input.queue("right", true);
        input.begin_frame();
        assert!(input.down("right"));
        assert!(input.pressed("right"));
        assert!(!input.released("right"));

        input.begin_frame();
        assert!(input.down("right"));
        assert!(!input.pressed("right"), "pressed não repete");

        input.queue("right", false);
        input.begin_frame();
        assert!(!input.down("right"));
        assert!(input.released("right"));
        assert!(!input.pressed("right"));

        input.begin_frame();
        assert!(!input.released("right"), "released não repete");
    }

    #[test]
    fn tap_inside_one_frame_keeps_both_transitions() {
        let mut input = InputState::new();
        input.begin_frame();
        input.queue("jump", true);
        input.queue("jump", false);
        input.begin_frame();
        assert!(!input.down("jump"));
        assert!(input.pressed("jump"), "tap não pode ser perdido");
        assert!(input.released("jump"));
    }

    #[test]
    fn opposite_keys_cancel_the_axis() {
        let mut input = InputState::new();
        input.begin_frame();
        input.queue("left", true);
        input.queue("right", true);
        input.begin_frame();
        assert_eq!(input.axis("left", "right"), 0.0);
    }

    #[test]
    fn recording_annotates_the_next_frame() {
        let mut input = InputState::new();
        input.start_recording();
        input.queue("right", true);
        input.begin_frame();
        input.queue("right", false);
        input.begin_frame();

        let events = input.drain_recorded();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].frame, 0);
        assert!(events[0].down);
        assert_eq!(events[1].frame, 1);
        assert!(!events[1].down);
        assert_eq!(input.frame(), 2);
        assert!(input.drain_recorded().is_empty(), "drain não duplica");

        input.stop_recording();
        input.queue("left", true);
        assert!(input.drain_recorded().is_empty(), "captura desligada");
    }

    #[test]
    fn release_all_queues_recorded_ups() {
        let mut input = InputState::new();
        input.start_recording();
        input.queue("a", true);
        input.queue("b", true);
        input.begin_frame();
        input.release_all();
        assert!(input.down("a"), "só aplica na fronteira");
        input.begin_frame();
        assert!(!input.down("a"));
        assert!(input.released("a"));
        let events = input.drain_recorded();
        assert_eq!(events.len(), 4);
        assert_eq!((events[2].frame, events[2].down), (1, false));
        assert_eq!((events[3].frame, events[3].down), (1, false));
    }

    #[test]
    fn actions_resolve_to_any_bound_key() {
        use std::collections::BTreeMap;

        let mut bindings = BTreeMap::new();
        bindings.insert(
            "jump".to_string(),
            vec!["space".to_string(), "z".to_string()],
        );
        bindings.insert("left".to_string(), vec!["a".to_string()]);
        bindings.insert("right".to_string(), vec!["d".to_string()]);

        let mut input = InputState::with_bindings(bindings);
        input.begin_frame();
        input.queue("space", true);
        input.queue("a", true);
        input.begin_frame();

        assert!(input.down("jump"), "ação resolve qualquer tecla");
        assert!(input.pressed("jump"));
        assert!(input.down("left"));
        assert!(!input.down("right"));
        assert_eq!(input.axis("left", "right"), -1.0);

        input.queue("space", false);
        input.begin_frame();
        assert!(!input.down("jump"));
        assert!(input.released("jump"));
        assert!(input.down("left"), "outra tecla da ação continua válida");
    }
}
