//! Versioned `.pak` container (ENG-10-02): deterministic entry table with
//! offsets, sizes and FNV-1a checksums, mmap with explicit loaded fallback and
//! lazy per-entry loading. Sources (PNG/TOML/Luau) remain the source of truth;
//! the `.pak` is only a derived build artifact.
mod format;
mod index;
mod reader;
mod writer;

pub use format::{
    EntryKind, MAX_ENTRIES, MAX_ENTRY_BYTES, MAX_NAME, MAX_PAK_BYTES, PAK_MAGIC, PAK_VERSION,
};
pub use reader::{Backing, EntryInfo, LoadStats, Pak};
pub use writer::PakBuilder;
