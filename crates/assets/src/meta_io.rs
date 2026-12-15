//! Leitura/escrita e identidade do sidecar TOML (PNG + TOML = fonte da verdade).
use std::path::Path;

use api::EngineError;

use crate::meta::{AssetMeta, normalise_meta};
use crate::meta_check::validate_meta;

pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub fn hash_hex(bytes: &[u8]) -> String {
    format!("{:016x}", fnv1a(bytes))
}

pub fn png_dimensions(path: &Path) -> Result<(u32, u32), EngineError> {
    let file = std::fs::File::open(path).map_err(|e| {
        EngineError::new(
            "E100",
            format!("não consegui abrir {}: {e}", path.display()),
            "verifique o PNG",
        )
    })?;
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let reader = decoder.read_info().map_err(|e| {
        EngineError::new(
            "E100",
            format!("PNG corrompido {}: {e}", path.display()),
            "re-exporte o PNG",
        )
    })?;
    let info = reader.info();
    Ok((info.width, info.height))
}

/// Carrega `<stem>.toml` ao lado de `png`; ausente = metadados padrão.
pub fn load_sidecar(png: &Path) -> Result<Option<AssetMeta>, EngineError> {
    let path = png.with_extension("toml");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|e| {
        EngineError::new(
            "E148",
            format!("não consegui ler sidecar {}: {e}", path.display()),
            "verifique permissões do TOML ao lado do PNG",
        )
    })?;
    let mut meta: AssetMeta = toml::from_str(&text).map_err(|e| {
        EngineError::new(
            "E148",
            format!("sidecar inválido: {e}"),
            "use frames/fps/pivot/hitbox/tags e [[animation]] name/from/to/fps",
        )
        .at(path.display().to_string(), 0)
    })?;
    normalise_meta(&mut meta);
    let (width, height) = png_dimensions(png)?;
    validate_meta(&meta, width, height).map_err(|e| e.at(path.display().to_string(), 0))?;
    if let Some(expected) = &meta.image_hash {
        let bytes = std::fs::read(png).map_err(|e| {
            EngineError::new(
                "E155",
                format!("não consegui ler {}: {e}", png.display()),
                "verifique o PNG ou reabra o asset no editor",
            )
        })?;
        let actual = hash_hex(&bytes);
        if expected != &actual {
            return Err(EngineError::new(
                "E155",
                format!(
                    "par PNG/TOML inconsistente: image_hash {} difere do PNG {}",
                    expected, actual
                ),
                "restaure o par salvo pelo editor (ou regrave o sidecar) antes de usar o asset",
            )
            .at(path.display().to_string(), 0));
        }
    }
    Ok(Some(meta))
}

/// Serializa metadados em TOML determinístico (ordem fixa de campos).
pub fn render_sidecar(meta: &AssetMeta) -> Result<String, EngineError> {
    let mut meta = meta.clone();
    normalise_meta(&mut meta);
    toml::to_string(&meta).map_err(|e| {
        EngineError::new(
            "E148",
            format!("não consegui serializar sidecar: {e}"),
            "verifique campos dos metadados (listas/strings)",
        )
    })
}

/// Sidecars presentes em `dir` que não têm PNG correspondente.
pub fn orphan_sidecars(dir: &Path) -> Vec<EngineError> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut errors = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        if path.with_extension("png").is_file() {
            continue;
        }
        errors.push(
            EngineError::new(
                "E148",
                format!("sidecar sem PNG: {}", path.display()),
                "crie o PNG ao lado ou remova o TOML órfão",
            )
            .at(path.display().to_string(), 0),
        );
    }
    errors
}
