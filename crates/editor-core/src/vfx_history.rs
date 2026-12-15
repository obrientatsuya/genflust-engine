//! Histórico do documento VFX (ENG-08-02-S04): undo/redo por documento com
//! limite real de memória comunicado, sem teto de passos.
use api::EngineError;

use juice::VfxDoc;

pub const VFX_HISTORY_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone)]
struct Entry {
    label: String,
    before: VfxDoc,
    after: VfxDoc,
}

#[derive(Debug, Clone)]
pub struct VfxHistory {
    entries: Vec<Entry>,
    cursor: usize,
    limit_bytes: usize,
    bytes: usize,
}

impl Default for VfxHistory {
    fn default() -> Self {
        Self::new()
    }
}

impl VfxHistory {
    pub fn new() -> Self {
        Self::with_limit(VFX_HISTORY_BYTES)
    }

    pub fn with_limit(limit_bytes: usize) -> Self {
        Self {
            entries: Vec::new(),
            cursor: 0,
            limit_bytes,
            bytes: 0,
        }
    }

    fn entry_bytes(doc: &VfxDoc) -> usize {
        toml::to_string(doc)
            .map(|s| s.len())
            .unwrap_or(1024)
            .max(256)
    }

    pub fn record(
        &mut self,
        label: &str,
        before: &VfxDoc,
        after: &VfxDoc,
    ) -> Result<(), EngineError> {
        let added = Self::entry_bytes(before) + Self::entry_bytes(after);
        let redo_bytes: usize = self.entries[self.cursor..]
            .iter()
            .map(|e| Self::entry_bytes(&e.before) + Self::entry_bytes(&e.after))
            .sum();
        let kept = self.bytes.saturating_sub(redo_bytes);
        if kept + added > self.limit_bytes {
            return Err(EngineError::new(
                "E157",
                format!(
                    "histórico VFX atingiu o limite de memória: {} bytes usados, {} necessários, limite {}",
                    kept, added, self.limit_bytes
                ),
                "salve e reabra o efeito para limpar o histórico ou aumente o limite",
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

    pub fn undo(&mut self) -> Option<(String, VfxDoc)> {
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        let entry = &self.entries[self.cursor];
        Some((entry.label.clone(), entry.before.clone()))
    }

    pub fn redo(&mut self) -> Option<(String, VfxDoc)> {
        if self.cursor >= self.entries.len() {
            return None;
        }
        let entry = &self.entries[self.cursor];
        self.cursor += 1;
        Some((entry.label.clone(), entry.after.clone()))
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

    pub fn bytes_used(&self) -> usize {
        self.bytes
    }

    pub fn set_limit(&mut self, bytes: usize) {
        self.limit_bytes = bytes;
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.cursor = 0;
        self.bytes = 0;
    }
}
