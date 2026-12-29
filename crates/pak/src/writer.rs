//! Deterministic `.pak` writer: entries sorted by name, fixed little-endian
//! fields, entry checksums and index checksum. Sources are never modified.
use std::collections::BTreeMap;
use std::path::Path;

use api::EngineError;

use crate::format::{
    ENTRY_FIXED_LEN, EntryKind, HEADER_LEN, MAX_ENTRIES, MAX_ENTRY_BYTES, MAX_PAK_BYTES, PAK_MAGIC,
    PAK_VERSION, fnv1a, pak_err, push_u16, push_u32, push_u64, validate_name,
};

#[derive(Default)]
pub struct PakBuilder {
    entries: BTreeMap<String, (EntryKind, Vec<u8>)>,
}

impl PakBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }

    pub fn entries_len(&self) -> usize {
        self.entries.len()
    }

    pub fn add(
        &mut self,
        kind: EntryKind,
        name: &str,
        bytes: impl Into<Vec<u8>>,
    ) -> Result<(), EngineError> {
        validate_name(name)?;
        let bytes = bytes.into();
        if bytes.len() > MAX_ENTRY_BYTES {
            return Err(pak_err(
                format!("entrada '{name}' excede {MAX_ENTRY_BYTES} bytes"),
                "reduza o recurso ou divida o arquivo",
            ));
        }
        if self.entries.contains_key(name) {
            return Err(pak_err(
                format!("entrada duplicada: {name}"),
                "remova a duplicata do build",
            ));
        }
        if self.entries.len() >= MAX_ENTRIES {
            return Err(pak_err(
                format!("mais de {MAX_ENTRIES} entradas"),
                "reduza a quantidade de recursos do projeto",
            ));
        }
        self.entries.insert(name.to_string(), (kind, bytes));
        Ok(())
    }

    /// Serializes the whole container (deterministic for the same entries).
    pub fn build(&self) -> Result<Vec<u8>, EngineError> {
        let index_size: usize = self
            .entries
            .keys()
            .map(|name| ENTRY_FIXED_LEN + name.len())
            .sum();
        let data_offset = HEADER_LEN + index_size;
        if data_offset > MAX_PAK_BYTES as usize {
            return Err(pak_err("índice excedeu limite", "reduza o pacote"));
        }
        let mut data = Vec::new();
        let mut index = Vec::with_capacity(index_size);
        for (name, (kind, bytes)) in &self.entries {
            let offset = data_offset
                .checked_add(data.len())
                .ok_or_else(|| pak_err("offset estourou", "reduza o pacote"))?;
            let checksum = fnv1a(bytes);
            push_u16(&mut index, name.len() as u16);
            index.push(kind.as_u8());
            index.push(0);
            push_u64(&mut index, offset as u64);
            push_u64(&mut index, bytes.len() as u64);
            push_u64(&mut index, checksum);
            index.extend_from_slice(name.as_bytes());
            data.extend_from_slice(bytes);
        }
        debug_assert_eq!(index.len(), index_size);
        let total = (data_offset as u64).saturating_add(data.len() as u64);
        if total > MAX_PAK_BYTES {
            return Err(pak_err(
                format!("pacote excede {MAX_PAK_BYTES} bytes"),
                "reduza assets/scripts do projeto",
            ));
        }
        let mut out = Vec::with_capacity(data_offset + data.len());
        out.extend_from_slice(PAK_MAGIC);
        push_u32(&mut out, PAK_VERSION);
        push_u32(&mut out, self.entries.len() as u32);
        push_u64(&mut out, index.len() as u64);
        push_u64(&mut out, data_offset as u64);
        push_u64(&mut out, fnv1a(&index));
        out.extend_from_slice(&index);
        out.extend_from_slice(&data);
        Ok(out)
    }

    /// Writes atomically (`*.tmp` then rename) and returns the final byte size.
    pub fn write_to(&self, path: &Path) -> Result<u64, EngineError> {
        let bytes = self.build()?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| io_err(path, e))?;
        }
        let tmp = path.with_extension("pak.tmp");
        std::fs::write(&tmp, &bytes).map_err(|e| io_err(&tmp, e))?;
        if path.exists() {
            std::fs::remove_file(path).map_err(|e| io_err(path, e))?;
        }
        std::fs::rename(&tmp, path).map_err(|e| io_err(path, e))?;
        Ok(bytes.len() as u64)
    }
}

fn io_err(path: &Path, e: std::io::Error) -> EngineError {
    EngineError::new(
        "E144",
        format!("could not write {}: {e}", path.display()),
        "check permissions in out/build/",
    )
}
