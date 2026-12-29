//! Parses and strictly validates the `.pak` header/index without touching
//! entry payloads (lazy loading starts clean).
use std::collections::BTreeMap;

use api::EngineError;

use crate::format::{
    ENTRY_FIXED_LEN, EntryKind, HEADER_LEN, MAX_ENTRIES, MAX_ENTRY_BYTES, MAX_PAK_BYTES, PAK_MAGIC,
    PAK_VERSION, fnv1a, pak_err, read_u16, read_u32, read_u64, validate_name,
};

pub(crate) fn parse_index(
    bytes: &[u8],
) -> Result<(Vec<crate::reader::EntryInfo>, BTreeMap<String, usize>), EngineError> {
    if bytes.len() > MAX_PAK_BYTES as usize {
        return Err(pak_err(
            format!("arquivo excede {MAX_PAK_BYTES} bytes"),
            "reduza o pacote",
        ));
    }
    if bytes.len() < HEADER_LEN || &bytes[..8] != PAK_MAGIC {
        return Err(pak_err(
            "magic ausente ou desconhecido",
            "use um game.pak gerado por engine build",
        ));
    }
    let version = read_u32(bytes, 8).ok_or_else(|| corrupt("versão"))?;
    if version != PAK_VERSION {
        return Err(pak_err(
            format!("versão {version} incompatível (esperado {PAK_VERSION})"),
            "reconstrua o pak com o mesmo engine build",
        ));
    }
    let count = read_u32(bytes, 12).ok_or_else(|| corrupt("contagem"))? as usize;
    if count > MAX_ENTRIES {
        return Err(pak_err(
            format!("{count} entradas excedem o limite {MAX_ENTRIES}"),
            "reduza o pacote",
        ));
    }
    let index_size = read_u64(bytes, 16).ok_or_else(|| corrupt("index_size"))? as usize;
    let data_offset = read_u64(bytes, 24).ok_or_else(|| corrupt("data_offset"))? as usize;
    let index_checksum = read_u64(bytes, 32).ok_or_else(|| corrupt("index_checksum"))?;
    if data_offset != HEADER_LEN.saturating_add(index_size)
        || index_size > bytes.len().saturating_sub(HEADER_LEN)
    {
        return Err(corrupt("tamanho do índice"));
    }
    let index_bytes = &bytes[HEADER_LEN..data_offset];
    if fnv1a(index_bytes) != index_checksum {
        return Err(pak_err(
            "checksum do índice divergente",
            "reconstrua o pak com engine build",
        ));
    }
    let mut entries = Vec::with_capacity(count);
    let mut pos = 0usize;
    let mut total_size = 0u64;
    for _ in 0..count {
        let name_len = read_u16(index_bytes, pos).ok_or_else(|| corrupt("nome"))? as usize;
        let kind_raw = *index_bytes.get(pos + 2).ok_or_else(|| corrupt("kind"))?;
        let _flags = *index_bytes.get(pos + 3).ok_or_else(|| corrupt("flags"))?;
        let offset = read_u64(index_bytes, pos + 4).ok_or_else(|| corrupt("offset"))?;
        let size = read_u64(index_bytes, pos + 12).ok_or_else(|| corrupt("size"))?;
        let checksum = read_u64(index_bytes, pos + 20).ok_or_else(|| corrupt("checksum"))?;
        let name_start = pos + ENTRY_FIXED_LEN;
        let name_bytes = index_bytes
            .get(name_start..name_start + name_len)
            .ok_or_else(|| corrupt("nome truncado"))?;
        let name = std::str::from_utf8(name_bytes)
            .map_err(|_| corrupt("nome UTF-8"))?
            .to_string();
        validate_name(&name)?;
        let kind = EntryKind::from_u8(kind_raw)
            .ok_or_else(|| pak_err(format!("kind desconhecido: {kind_raw}"), "reconstrua o pak"))?;
        if size > MAX_ENTRY_BYTES as u64 {
            return Err(pak_err(
                format!("entrada '{name}' excede {MAX_ENTRY_BYTES} bytes"),
                "reduza o recurso ou divida o arquivo",
            ));
        }
        let start = usize::try_from(offset).map_err(|_| corrupt("offset"))?;
        let len = usize::try_from(size).map_err(|_| corrupt("size"))?;
        let end = start.checked_add(len).ok_or_else(|| corrupt("range"))?;
        if start < data_offset || end > bytes.len() {
            return Err(corrupt("entrada fora do arquivo"));
        }
        total_size = total_size.saturating_add(size);
        pos = name_start + name_len;
        entries.push(crate::reader::EntryInfo {
            name,
            kind,
            offset,
            size,
            checksum,
        });
    }
    if pos != index_bytes.len() {
        return Err(corrupt("sobra no índice"));
    }
    if total_size > MAX_PAK_BYTES {
        return Err(pak_err("payload total excede limite", "reduza o pacote"));
    }
    let mut map = BTreeMap::new();
    for (i, entry) in entries.iter().enumerate() {
        if entry.name.is_empty() {
            return Err(corrupt("nome vazio"));
        }
        if map.insert(entry.name.clone(), i).is_some() {
            return Err(pak_err(
                format!("entrada duplicada: {}", entry.name),
                "reconstrua o pak com engine build",
            ));
        }
    }
    Ok((entries, map))
}

fn corrupt(what: &str) -> EngineError {
    pak_err(
        format!("estrutura inválida ({what})"),
        "reconstrua o pak com engine build",
    )
}
