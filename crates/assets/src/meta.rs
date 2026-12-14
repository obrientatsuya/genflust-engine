//! Sidecar TOML de asset (ENGINE_VISION2 §4.8): animações, fps, pivô,
//! hitbox e tags ao lado do PNG. Fonte da verdade continua PNG + TOML; o
//! agente ajusta metadados, nunca pixels.

use std::path::Path;

use api::EngineError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Animation {
    pub name: String,
    #[serde(default)]
    pub from: u32,
    #[serde(default)]
    pub to: u32,
    #[serde(default = "default_fps")]
    pub fps: u32,
}

fn default_fps() -> u32 {
    8
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetMeta {
    pub frames: u32,
    pub fps: u32,
    pub pivot: Option<[f32; 2]>,
    pub hitbox: Option<[f32; 4]>,
    pub tags: Vec<String>,
    #[serde(rename = "animation", alias = "animations")]
    pub animations: Vec<Animation>,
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
    if meta.frames == 0 {
        meta.frames = 1;
    }
    if meta.fps == 0 {
        meta.fps = 8;
    }
    for animation in &meta.animations {
        if animation.name.is_empty() || animation.to < animation.from {
            return Err(EngineError::new(
                "E148",
                format!("animação inválida no sidecar: {}", animation.name),
                "use name não vazio e to >= from",
            )
            .at(path.display().to_string(), 0));
        }
    }
    Ok(Some(meta))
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
