//! Input por tick (ENGINE_VISION2 §2.3/§3.6): estado normalizado, transições
//! `pressed`/`released` válidas só no frame da mudança e eixos -1/0/1.
//!
//! O backend (janela/replay) enfileira eventos; a fronteira do tick aplica a
//! fila e limpa as transições do frame anterior. Consultas são puras (R9).

use std::collections::BTreeSet;

use api::InputSource;

#[derive(Debug, Default, Clone)]
pub struct InputState {
    down: BTreeSet<String>,
    pressed: BTreeSet<String>,
    released: BTreeSet<String>,
    /// Eventos coletados pelo backend para a próxima fronteira.
    pending: Vec<(String, bool)>,
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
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
    }

    /// Evento para a próxima fronteira; não altera o estado atual.
    pub fn queue(&mut self, key: &str, down: bool) {
        self.pending.push((key.to_string(), down));
    }

    /// Aplica um evento imediatamente (backend já na fronteira do tick).
    pub fn set_down(&mut self, key: &str, down: bool) {
        self.apply(key, down);
    }

    pub fn clear(&mut self) {
        self.down.clear();
        self.pressed.clear();
        self.released.clear();
        self.pending.clear();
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
    fn down(&self, key: &str) -> bool {
        self.down.contains(key)
    }

    fn pressed(&self, key: &str) -> bool {
        self.pressed.contains(key)
    }

    fn released(&self, key: &str) -> bool {
        self.released.contains(key)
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
}
