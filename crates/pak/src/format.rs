//! Binary layout constants, entry kinds and validation shared by writer and
//! reader. Header is 40 bytes: magic, version, count, index size, data offset
//! and index checksum. Index entries are sorted by name for deterministic
//! bytes and stable lookup.
use api::EngineError;

pub const PAK_MAGIC: &[u8; 8] = b"GENFPAK\0";
pub const PAK_VERSION: u32 = 1;
pub const HEADER_LEN: usize = 40;
pub const ENTRY_FIXED_LEN: usize = 2 + 1 + 1 + 8 + 8 + 8;
pub const MAX_ENTRIES: usize = 8192;
pub const MAX_NAME: usize = 240;
pub const MAX_ENTRY_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_PAK_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EntryKind {
    Config = 0,
    Scene = 1,
    Bytecode = 2,
    Test = 3,
    Vfx = 4,
    AssetIndex = 5,
    Atlas = 6,
    Palette = 7,
    Map = 8,
    Meta = 9,
    Binary = 10,
    Text = 11,
}

impl EntryKind {
    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(value: u8) -> Option<Self> {
        Some(match value {
            0 => Self::Config,
            1 => Self::Scene,
            2 => Self::Bytecode,
            3 => Self::Test,
            4 => Self::Vfx,
            5 => Self::AssetIndex,
            6 => Self::Atlas,
            7 => Self::Palette,
            8 => Self::Map,
            9 => Self::Meta,
            10 => Self::Binary,
            11 => Self::Text,
            _ => return None,
        })
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Config => "config",
            Self::Scene => "scene",
            Self::Bytecode => "bytecode",
            Self::Test => "test",
            Self::Vfx => "vfx",
            Self::AssetIndex => "asset_index",
            Self::Atlas => "atlas",
            Self::Palette => "palette",
            Self::Map => "map",
            Self::Meta => "meta",
            Self::Binary => "binary",
            Self::Text => "text",
        }
    }
}

pub(crate) fn pak_err(msg: impl AsRef<str>, fix: impl Into<String>) -> EngineError {
    EngineError::new("E174", format!("pak inválido: {}", msg.as_ref()), fix)
}

/// Safe relative logical path inside the container (always `/` separated).
pub(crate) fn validate_name(name: &str) -> Result<(), EngineError> {
    let fix = "use caminhos relativos com `/` dentro do projeto (sem `..` nem absoluto)";
    if name.is_empty() || name.len() > MAX_NAME {
        return Err(pak_err(format!("nome de entrada inválido: {name:?}"), fix));
    }
    if name.starts_with('/') || name.contains('\\') || name.contains('\0') {
        return Err(pak_err(format!("nome de entrada inseguro: {name}"), fix));
    }
    if name
        .split('/')
        .any(|part| part.is_empty() || part == ".." || part == ".")
    {
        return Err(pak_err(format!("nome de entrada inseguro: {name}"), fix));
    }
    if !name.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
        return Err(pak_err(format!("nome de entrada não-ASCII: {name}"), fix));
    }
    Ok(())
}

pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub(crate) fn read_u16(bytes: &[u8], at: usize) -> Option<u16> {
    let slice = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

pub(crate) fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let slice = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

pub(crate) fn read_u64(bytes: &[u8], at: usize) -> Option<u64> {
    let slice = bytes.get(at..at + 8)?;
    Some(u64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}

pub(crate) fn push_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn push_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}
