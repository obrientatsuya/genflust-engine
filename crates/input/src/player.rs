//! Estado de input de um jogador (ENG-12-04), com transições de tick e
//! snapshot serializável. Ordenação sempre estável (`BTreeSet`/`Vec`).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default)]
pub(crate) struct PlayerInput {
    pub(crate) down: BTreeSet<String>,
    pub(crate) pressed: BTreeSet<String>,
    pub(crate) released: BTreeSet<String>,
    pub(crate) pending: Vec<(String, bool)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PlayerInputSnapshot {
    #[serde(default)]
    pub down: Vec<String>,
    #[serde(default)]
    pub pressed: Vec<String>,
    #[serde(default)]
    pub released: Vec<String>,
    #[serde(default)]
    pub pending: Vec<(String, bool)>,
}

impl PlayerInput {
    pub(crate) fn begin_frame(&mut self) {
        self.pressed.clear();
        self.released.clear();
        let mut pending = std::mem::take(&mut self.pending);
        for (key, down) in pending.drain(..) {
            self.apply(&key, down);
        }
        self.pending = pending;
    }

    pub(crate) fn queue(&mut self, key: &str, down: bool) {
        self.pending.push((key.to_string(), down));
    }

    pub(crate) fn set_down(&mut self, key: &str, down: bool) {
        self.apply(key, down);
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

    pub(crate) fn from_snapshot(p: &PlayerInputSnapshot) -> Self {
        Self {
            down: p.down.iter().cloned().collect(),
            pressed: p.pressed.iter().cloned().collect(),
            released: p.released.iter().cloned().collect(),
            pending: p.pending.clone(),
        }
    }

    pub(crate) fn snapshot(&self) -> PlayerInputSnapshot {
        PlayerInputSnapshot {
            down: self.down.iter().cloned().collect(),
            pressed: self.pressed.iter().cloned().collect(),
            released: self.released.iter().cloned().collect(),
            pending: self.pending.clone(),
        }
    }

    pub(crate) fn clear(&mut self) {
        self.down.clear();
        self.pressed.clear();
        self.released.clear();
        self.pending.clear();
    }
}
