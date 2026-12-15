//! I/O TOML de VFX (`vfx/<nome>.toml`), hash de revisão e diagnóstico de
//! dependências (ENG-08-01-S04/02-S04/03-S03).
use std::collections::BTreeMap;
use std::path::Path;

use api::EngineError;

use crate::vfx_schema::VfxDoc;
use crate::vfx_validate::vfx_err;

pub fn load_vfx_file(path: &Path) -> Result<VfxDoc, EngineError> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        vfx_err(format!("não consegui ler efeito {}: {e}", path.display()))
            .at(path.display().to_string(), 0)
    })?;
    let doc: VfxDoc = toml::from_str(&text)
        .map_err(|e| vfx_err(format!("TOML inválido: {e}")).at(path.display().to_string(), 0))?;
    doc.validate()
        .map_err(|e| e.at(path.display().to_string(), 0))?;
    if let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        && stem != doc.name
    {
        return Err(vfx_err(format!(
            "nome '{}' difere do arquivo vfx/{stem}.toml",
            doc.name
        ))
        .at(path.display().to_string(), 0));
    }
    Ok(doc)
}

pub fn render_vfx(doc: &VfxDoc) -> Result<String, EngineError> {
    doc.validate()?;
    toml::to_string(doc).map_err(|e| vfx_err(format!("falha ao serializar TOML: {e}")))
}

pub fn default_vfx_text(name: &str) -> Result<String, EngineError> {
    render_vfx(&VfxDoc::template(name))
}

/// Lê `vfx/*.toml` em ordem estável; devolve os válidos e TODOS os erros.
pub fn load_vfx_dir(root: &Path) -> (BTreeMap<String, VfxDoc>, Vec<EngineError>) {
    let dir = root.join("vfx");
    let mut docs = BTreeMap::new();
    let mut errors = Vec::new();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return (docs, errors);
    };
    let mut paths: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("toml"))
        .collect();
    paths.sort();
    for path in paths {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        match load_vfx_file(&path) {
            Ok(doc) => {
                docs.insert(stem, doc);
            }
            Err(err) => errors.push(err),
        }
    }
    (docs, errors)
}

pub fn vfx_revision(path: &Path) -> Result<String, EngineError> {
    let bytes = std::fs::read(path)
        .map_err(|e| vfx_err(format!("não consegui ler {}: {e}", path.display())))?;
    Ok(format!("{:016x}", fnv1a(&bytes)))
}

pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Dependências faltantes no projeto (audio/texture) viram E161.
pub fn dependency_errors(
    doc: &VfxDoc,
    features: &[String],
    asset_exists: impl Fn(&str) -> bool,
) -> Vec<EngineError> {
    let mut out = Vec::new();
    let deps = doc.dependencies();
    if deps.needs_audio && !features.iter().any(|f| f == "audio") {
        out.push(
            EngineError::new(
                "E161",
                format!(
                    "efeito '{}' declara [[sound]] mas o projeto não tem a capacidade audio",
                    doc.name
                ),
                "adicione features = [\"audio\"] no engine.toml ou remova [[sound]] do efeito",
            )
            .at(format!("vfx/{}.toml", doc.name), 0),
        );
    }
    for texture in &deps.textures {
        if !asset_exists(texture) {
            out.push(
                EngineError::new(
                    "E161",
                    format!(
                        "efeito '{}' referencia textura inexistente: {texture}",
                        doc.name
                    ),
                    format!("crie assets/{texture}.png ou remova emitter.texture"),
                )
                .at(format!("vfx/{}.toml", doc.name), 0),
            );
        }
    }
    out
}

/// Referências `juice.fx("nome", ...)` em um texto Luau (check de dependência).
pub fn fx_references(text: &str) -> Vec<(usize, String)> {
    let mut refs = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let mut rest = line;
        while let Some(pos) = rest.find("juice.fx(") {
            rest = &rest[pos + "juice.fx(".len()..];
            let trimmed = rest.trim_start();
            let Some(quote) = trimmed.chars().next() else {
                break;
            };
            if quote != '"' && quote != '\'' {
                continue;
            }
            let inner = &trimmed[1..];
            if let Some(end) = inner.find(quote) {
                refs.push((index + 1, inner[..end].to_string()));
                rest = &inner[end + 1..];
            }
        }
    }
    refs
}
