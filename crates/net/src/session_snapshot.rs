//! Montagem de snapshots chunked do resync (ENG-12-10): bounds-checked,
//! metadados consistentes, sem aplicar nada antes de todos os chunks.

use std::collections::BTreeMap;

use crate::session_config::SessionError;
use crate::wire::{MAX_CHUNK_BYTES, MAX_SNAPSHOT_BYTES};

const MAX_SNAPSHOT_CHUNKS: u16 = 256;

struct SnapshotRx {
    total: u16,
    tick: u64,
    expected_hash: u64,
    parts: BTreeMap<u16, Vec<u8>>,
}

pub(crate) struct SnapshotChunkMeta {
    pub snapshot_id: u32,
    pub seq: u16,
    pub total: u16,
    pub tick: u64,
    pub expected_hash: u64,
}

pub(crate) struct AssembledSnapshot {
    pub from: u8,
    pub snapshot_id: u32,
    pub tick: u64,
    pub expected_hash: u64,
    pub bytes: Vec<u8>,
}

#[derive(Default)]
pub(crate) struct SnapshotCollector {
    rx: BTreeMap<(u8, u32), SnapshotRx>,
}

impl SnapshotCollector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(
        &mut self,
        from: u8,
        meta: SnapshotChunkMeta,
        bytes: Vec<u8>,
    ) -> Result<Option<AssembledSnapshot>, SessionError> {
        let SnapshotChunkMeta {
            snapshot_id,
            seq,
            total,
            tick,
            expected_hash,
        } = meta;
        if total == 0
            || total > MAX_SNAPSHOT_CHUNKS
            || seq >= total
            || bytes.len() > MAX_CHUNK_BYTES
        {
            return Err(SessionError::Snapshot("chunk inválido".into()));
        }
        let key = (from, snapshot_id);
        let rx = self.rx.entry(key).or_insert_with(|| SnapshotRx {
            total,
            tick,
            expected_hash,
            parts: BTreeMap::new(),
        });
        if rx.total != total || rx.tick != tick || rx.expected_hash != expected_hash {
            self.rx.remove(&key);
            return Err(SessionError::Snapshot(
                "metadados de snapshot divergentes".into(),
            ));
        }
        rx.parts.insert(seq, bytes);
        let size: usize = rx.parts.values().map(Vec::len).sum();
        if size > MAX_SNAPSHOT_BYTES {
            self.rx.remove(&key);
            return Err(SessionError::SnapshotTooLarge);
        }
        if rx.parts.len() < total as usize {
            return Ok(None);
        }
        let rx = self
            .rx
            .remove(&key)
            .ok_or_else(|| SessionError::Snapshot("rx ausente".into()))?;
        let mut assembled = Vec::with_capacity(size);
        for seq in 0..total {
            let part = rx
                .parts
                .get(&seq)
                .ok_or_else(|| SessionError::Snapshot("chunk ausente".into()))?;
            assembled.extend_from_slice(part);
        }
        Ok(Some(AssembledSnapshot {
            from,
            snapshot_id,
            tick: rx.tick,
            expected_hash: rx.expected_hash,
            bytes: assembled,
        }))
    }

    pub fn clear(&mut self) {
        self.rx.clear();
    }
}
