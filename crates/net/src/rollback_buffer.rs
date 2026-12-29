//! Buffer circular de snapshots do rollback (ENG-12-07).
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameSnapshot {
    pub tick: u64,
    pub bytes: Vec<u8>,
    pub checksum: u64,
}

/// Guarda o estado no *início* de cada tick; limita a janela de rollback.
#[derive(Debug, Default)]
pub struct SnapshotBuffer {
    slots: BTreeMap<u64, FrameSnapshot>,
    max_frames: usize,
}

impl SnapshotBuffer {
    pub fn new(max_frames: usize) -> Self {
        Self {
            slots: BTreeMap::new(),
            max_frames: max_frames.max(1),
        }
    }

    pub fn push(&mut self, snapshot: FrameSnapshot) {
        let tick = snapshot.tick;
        self.slots.insert(tick, snapshot);
        let cutoff = tick.saturating_sub(self.max_frames as u64 - 1);
        self.slots.retain(|t, _| *t >= cutoff);
    }

    pub fn get(&self, tick: u64) -> Option<&FrameSnapshot> {
        self.slots.get(&tick)
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    pub fn clear(&mut self) {
        self.slots.clear();
    }
}
