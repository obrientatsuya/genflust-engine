//! `.pak` reader: mmap with explicit loaded fallback, strict validation and
//! lazy per-entry checksum-verified cache lifecycle.
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use api::EngineError;

use crate::format::{EntryKind, fnv1a, pak_err};
use crate::index::parse_index;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backing {
    Mapped,
    Loaded,
}

impl Backing {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mapped => "mmap",
            Self::Loaded => "loaded",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryInfo {
    pub name: String,
    pub kind: EntryKind,
    pub offset: u64,
    pub size: u64,
    pub checksum: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadStats {
    pub opened_entries: usize,
    pub cached_entries: usize,
    pub bytes_loaded: u64,
    pub reads: usize,
}

enum Storage {
    Mapped(memmap2::Mmap),
    Loaded(Vec<u8>),
}

impl Storage {
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Mapped(map) => map,
            Self::Loaded(bytes) => bytes,
        }
    }
}

struct Cache {
    loaded: BTreeMap<String, Arc<[u8]>>,
    reads: Vec<String>,
    bytes_loaded: u64,
}

pub struct Pak {
    storage: Storage,
    backing: Backing,
    entries: Vec<EntryInfo>,
    index: BTreeMap<String, usize>,
    cache: Mutex<Cache>,
}

impl std::fmt::Debug for Pak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pak")
            .field("backing", &self.backing)
            .field("entries", &self.entries.len())
            .finish()
    }
}

impl Pak {
    /// Opens and validates the header/index only; entry payloads stay unloaded
    /// until first use. Tries mmap and falls back to a loaded buffer.
    pub fn open(path: &Path) -> Result<Self, EngineError> {
        let file = std::fs::File::open(path).map_err(|e| open_err(path, &e))?;
        let storage = match unsafe { memmap2::Mmap::map(&file) } {
            Ok(map) => Storage::Mapped(map),
            Err(_) => {
                drop(file);
                let bytes = std::fs::read(path).map_err(|e| open_err(path, &e))?;
                Storage::Loaded(bytes)
            }
        };
        Self::from_storage(storage)
    }

    /// Explicit fallback: reads the whole file without mmap.
    pub fn open_loaded(path: &Path) -> Result<Self, EngineError> {
        let bytes = std::fs::read(path).map_err(|e| open_err(path, &e))?;
        Self::from_storage(Storage::Loaded(bytes))
    }

    /// Parses from an owned byte buffer (deterministic tests/build checks).
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, EngineError> {
        Self::from_storage(Storage::Loaded(bytes))
    }

    fn from_storage(storage: Storage) -> Result<Self, EngineError> {
        let (backing, entries, index) = {
            let bytes = storage.bytes();
            let parsed = parse_index(bytes)?;
            (backing_of(&storage), parsed.0, parsed.1)
        };
        Ok(Self {
            storage,
            backing,
            entries,
            index,
            cache: Mutex::new(Cache {
                loaded: BTreeMap::new(),
                reads: Vec::new(),
                bytes_loaded: 0,
            }),
        })
    }

    pub fn backing(&self) -> Backing {
        self.backing
    }

    pub fn entries(&self) -> &[EntryInfo] {
        &self.entries
    }

    pub fn names(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.name.as_str()).collect()
    }

    pub fn info(&self, name: &str) -> Option<&EntryInfo> {
        self.index.get(name).map(|i| &self.entries[*i])
    }

    pub fn contains(&self, name: &str) -> bool {
        self.index.contains_key(name)
    }

    /// Loads and verifies one entry on first use; cached afterwards.
    pub fn entry(&self, name: &str) -> Result<Arc<[u8]>, EngineError> {
        let Some(&idx) = self.index.get(name) else {
            return Err(pak_err(
                format!("entrada ausente: {name}"),
                "gere o pak de novo com engine build ou confira o nome lógico",
            ));
        };
        let info = &self.entries[idx];
        let mut cache = self.cache.lock().expect("poisoned");
        if let Some(bytes) = cache.loaded.get(name) {
            return Ok(bytes.clone());
        }
        let start = usize::try_from(info.offset).map_err(|_| corrupt("offset"))?;
        let len = usize::try_from(info.size).map_err(|_| corrupt("size"))?;
        let end = start.checked_add(len).ok_or_else(|| corrupt("range"))?;
        let raw = self
            .storage
            .bytes()
            .get(start..end)
            .ok_or_else(|| corrupt("fora do arquivo"))?;
        if fnv1a(raw) != info.checksum {
            return Err(pak_err(
                format!("checksum divergente em '{name}'"),
                "reconstrua o pak com engine build (arquivo corrompido ou modificado)",
            ));
        }
        let bytes: Arc<[u8]> = Arc::from(raw);
        cache.loaded.insert(name.to_string(), bytes.clone());
        cache.reads.push(name.to_string());
        cache.bytes_loaded = cache.bytes_loaded.saturating_add(bytes.len() as u64);
        Ok(bytes)
    }

    /// Removes one cached payload (eviction/lifecycle); next access reloads.
    pub fn unload(&self, name: &str) -> bool {
        self.cache
            .lock()
            .expect("poisoned")
            .loaded
            .remove(name)
            .is_some()
    }

    pub fn clear_cache(&self) {
        let mut cache = self.cache.lock().expect("poisoned");
        cache.loaded.clear();
        cache.reads.clear();
        cache.bytes_loaded = 0;
    }

    pub fn stats(&self) -> LoadStats {
        let cache = self.cache.lock().expect("poisoned");
        LoadStats {
            opened_entries: self.entries.len(),
            cached_entries: cache.loaded.len(),
            bytes_loaded: cache.bytes_loaded,
            reads: cache.reads.len(),
        }
    }

    /// Entry names loaded so far, in first-use order (diagnostics/tests).
    pub fn loaded_names(&self) -> Vec<String> {
        self.cache.lock().expect("poisoned").reads.clone()
    }
}

fn open_err(path: &Path, e: &std::io::Error) -> EngineError {
    EngineError::new(
        "E174",
        format!("não consegui abrir pak {}: {e}", path.display()),
        "rode engine build no projeto ou confira o caminho do game.pak",
    )
}

fn corrupt(what: &str) -> EngineError {
    pak_err(
        format!("estrutura inválida ({what})"),
        "reconstrua o pak com engine build",
    )
}

fn backing_of(storage: &Storage) -> Backing {
    match storage {
        Storage::Mapped(_) => Backing::Mapped,
        Storage::Loaded(_) => Backing::Loaded,
    }
}
