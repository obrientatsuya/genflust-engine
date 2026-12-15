//! Histórico de comandos por documento (ENG-07-11-S01): undo/redo ilimitado
//! em passos, com limite real de memória comunicado (E157).
use api::EngineError;
use assets::{AssetMeta, Layer};
use gfx::Palette;

use crate::pixels::Symmetry;
use crate::selection::Selection;

pub const DEFAULT_HISTORY_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct SessionSnapshot {
    pub layers: Vec<Layer>,
    /// `[frame][layer][pixel]`.
    pub frames: Vec<Vec<Vec<u8>>>,
    pub active_frame: usize,
    pub active_layer: usize,
    pub selection: Option<Selection>,
    pub meta: AssetMeta,
    pub palette: Palette,
    pub color: u8,
    pub symmetry: Symmetry,
}

impl SessionSnapshot {
    pub fn bytes(&self) -> usize {
        let pixels: usize = self
            .frames
            .iter()
            .map(|frame| frame.iter().map(Vec::len).sum::<usize>())
            .sum();
        pixels + self.layers.len() * 64 + self.meta.tags.len() * 8 + 512
    }
}

#[derive(Debug, Clone)]
struct Entry {
    label: String,
    before: SessionSnapshot,
    after: SessionSnapshot,
}

#[derive(Debug, Clone)]
pub struct History {
    entries: Vec<Entry>,
    cursor: usize,
    limit_bytes: usize,
    bytes: usize,
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

impl History {
    pub fn new() -> Self {
        Self::with_limit(DEFAULT_HISTORY_BYTES)
    }

    /// Limite real de memória (não há teto artificial de passos).
    pub fn with_limit(limit_bytes: usize) -> Self {
        Self {
            entries: Vec::new(),
            cursor: 0,
            limit_bytes,
            bytes: 0,
        }
    }

    pub fn set_limit(&mut self, limit_bytes: usize) {
        self.limit_bytes = limit_bytes;
    }

    pub fn limit_bytes(&self) -> usize {
        self.limit_bytes
    }

    pub fn bytes_used(&self) -> usize {
        self.bytes
    }

    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }

    pub fn can_redo(&self) -> bool {
        self.cursor < self.entries.len()
    }

    pub fn undo_count(&self) -> usize {
        self.cursor
    }

    pub fn redo_count(&self) -> usize {
        self.entries.len() - self.cursor
    }

    /// Registra uma operação; se exceder o limite de memória, não altera o
    /// histórico e devolve o snapshot `before` para o chamador restaurar.
    pub fn record(
        &mut self,
        label: &str,
        before: &SessionSnapshot,
        after: &SessionSnapshot,
    ) -> Result<(), EngineError> {
        let added = before.bytes() + after.bytes();
        let redo_bytes: usize = self.entries[self.cursor..]
            .iter()
            .map(|e| e.before.bytes() + e.after.bytes())
            .sum();
        let kept = self.bytes.saturating_sub(redo_bytes);
        if kept + added > self.limit_bytes {
            return Err(EngineError::new(
                "E157",
                format!(
                    "histórico atingiu o limite de memória: {} bytes usados, {} necessários, limite {}",
                    kept, added, self.limit_bytes
                ),
                "salve e reabra o documento para limpar o histórico ou aumente o limite de memória",
            ));
        }
        self.entries.truncate(self.cursor);
        self.bytes = kept + added;
        self.entries.push(Entry {
            label: label.to_string(),
            before: before.clone(),
            after: after.clone(),
        });
        self.cursor += 1;
        Ok(())
    }

    pub fn undo(&mut self) -> Option<(String, SessionSnapshot)> {
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        let entry = &self.entries[self.cursor];
        Some((entry.label.clone(), entry.before.clone()))
    }

    pub fn redo(&mut self) -> Option<(String, SessionSnapshot)> {
        if self.cursor >= self.entries.len() {
            return None;
        }
        let entry = &self.entries[self.cursor];
        self.cursor += 1;
        Some((entry.label.clone(), entry.after.clone()))
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.cursor = 0;
        self.bytes = 0;
    }
}
