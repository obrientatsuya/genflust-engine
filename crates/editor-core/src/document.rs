//! Documento de sprite aberto pelo editor (ENG-07-01-S03): PNG + sidecar TOML
//! pela mesma fonte de verdade do CLI, com diagnóstico de referência inválida.
use std::path::{Path, PathBuf};

use api::EngineError;
use assets::{AssetMeta, load_png, load_sidecar, normalise_meta};
use cli::EngineConfig;
use gfx::Palette;

#[derive(Debug, Clone)]
pub struct SpriteDocument {
    pub name: String,
    pub png_path: PathBuf,
    pub sidecar_path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub meta: AssetMeta,
    pub palette: Palette,
    /// Hash estável do PNG + sidecar para conflito de edição externa.
    pub revision: String,
}

impl SpriteDocument {
    pub fn has_sidecar(&self) -> bool {
        self.sidecar_path.is_file()
    }
}

/// Abre `assets/<nome>.png` + `<nome>.toml` no projeto `root`.
pub fn open_sprite(root: &Path, name: &str) -> Result<SpriteDocument, EngineError> {
    validate_project(root)?;
    validate_sprite_name(name)?;
    let config = EngineConfig::load(root)?;
    let palette = load_palette(root, &config)?;
    let png_path = root.join("assets").join(format!("{name}.png"));
    if !png_path.is_file() {
        let referenced = references_sprite(root, name)?;
        let (msg, fix) = if let Some((file, line)) = referenced {
            (
                format!("invalid reference: sprite '{name}' cited in {file}:{line} without asset"),
                format!(
                    "create assets/{name}.png (engine art todo {name}) or remove the reference"
                ),
            )
        } else {
            (
                format!("sprite not found: {name}"),
                format!("use engine assets or register art with engine art todo {name}"),
            )
        };
        return Err(EngineError::new("E151", msg, fix).at(format!("assets/{name}.png"), 0));
    }
    let sidecar_path = png_path.with_extension("toml");
    let sprite = load_png(&png_path, &palette)?;
    let mut meta = load_sidecar(&png_path)?.unwrap_or_default();
    normalise_meta(&mut meta);
    let mut width = sprite.width;
    let mut height = sprite.height;
    let mut pixels = sprite.pixels;
    if let (Some(fw), Some(fh)) = (meta.frame_width, meta.frame_height) {
        let frames = meta.frames.max(1);
        if width != fw.saturating_mul(frames) || height != fh {
            return Err(EngineError::new(
                "E148",
                format!(
                    "PNG {}x{} does not match frame_width={fw} frame_height={fh} frames={frames}",
                    width, height
                ),
                "re-export the asset from the editor or remove frame_width/frame_height from the sidecar",
            )
            .at(sidecar_path.display().to_string(), 0));
        }
        pixels = pixels[..(fw as usize * fh as usize)].to_vec();
        width = fw;
        height = fh;
    }
    let revision = revision_of(&png_path, &sidecar_path)?;
    Ok(SpriteDocument {
        name: name.to_string(),
        png_path,
        sidecar_path,
        width,
        height,
        pixels,
        meta,
        palette,
        revision,
    })
}

/// Um projeto de editor precisa de `engine.toml` válido e `main.luau`.
pub fn validate_project(root: &Path) -> Result<(), EngineError> {
    if !root.join("engine.toml").is_file() {
        return Err(EngineError::new(
            "E151",
            format!("project has no engine.toml at {}", root.display()),
            "run engine edit at the project root or create one with engine new <name>",
        ));
    }
    EngineConfig::load(root)?;
    if !root.join("main.luau").is_file() {
        return Err(EngineError::new(
            "E151",
            "project has no main.luau",
            "create main.luau or run engine new <name>",
        ));
    }
    Ok(())
}

pub fn validate_sprite_name(name: &str) -> Result<(), EngineError> {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err(invalid_name(name));
    };
    let valid = first.is_ascii_lowercase()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
    if valid {
        Ok(())
    } else {
        Err(invalid_name(name))
    }
}

fn invalid_name(name: &str) -> EngineError {
    EngineError::new(
        "E151",
        format!("invalid sprite name: {name:?}"),
        "use lower_snake_case (a-z, 0-9, _ or -) without slash or dot",
    )
}

pub(crate) fn project_palette(root: &Path) -> Result<Palette, EngineError> {
    let config = EngineConfig::load(root)?;
    load_palette(root, &config)
}

fn load_palette(root: &Path, config: &EngineConfig) -> Result<Palette, EngineError> {
    let Some(rel) = &config.palette else {
        return Ok(Palette::default());
    };
    let path = Path::new(rel);
    if path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(EngineError::new(
            "E023",
            format!("palette outside project: {rel}"),
            "use a relative path inside the project in engine.toml palette",
        ));
    }
    Palette::load(&root.join(path))
}

pub(crate) fn revision_of(png: &Path, sidecar: &Path) -> Result<String, EngineError> {
    let mut data = std::fs::read(png).map_err(|e| {
        EngineError::new(
            "E151",
            format!("could not read {}: {e}", png.display()),
            "check PNG permissions",
        )
    })?;
    if sidecar.is_file() {
        data.extend(std::fs::read(sidecar).unwrap_or_default());
    }
    Ok(format!("{:016x}", assets::fnv1a(&data)))
}

/// Procura citações do sprite (`gfx.spr("nome")` em Luau ou `asset "nome"`
/// em cenas). Devolve arquivo relativo e linha se houver referência.
pub fn references_sprite(root: &Path, name: &str) -> Result<Option<(String, usize)>, EngineError> {
    for (file, line, referenced) in scan_references(root) {
        if referenced == name {
            return Ok(Some((file, line)));
        }
    }
    Ok(None)
}

/// Diagnóstico de referências do projeto: sprites citados sem PNG (placeholders)
/// e nomes de referência inválidos. Não altera arquivos.
pub fn diagnose_references(root: &Path) -> Result<Vec<String>, EngineError> {
    let mut diagnostics = Vec::new();
    for (file, line, name) in scan_references(root) {
        if validate_sprite_name(&name).is_err() {
            diagnostics.push(format!("{file}:{line}: invalid reference (name): {name}"));
        } else if !root.join("assets").join(format!("{name}.png")).is_file() {
            diagnostics.push(format!("{file}:{line}: placeholder without art: {name}"));
        }
    }
    diagnostics.sort();
    diagnostics.dedup();
    Ok(diagnostics)
}

fn scan_references(root: &Path) -> Vec<(String, usize, String)> {
    let mut files = Vec::new();
    collect_luau(&root.join("controllers"), &mut files);
    let main = root.join("main.luau");
    if main.is_file() {
        files.push(main);
    }
    let scenes = root.join("scenes");
    if let Ok(entries) = std::fs::read_dir(&scenes) {
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("toml"))
            .collect();
        paths.sort();
        files.extend(paths);
    }
    files.sort();
    files.dedup();
    let mut refs = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            let mut rest = line;
            while let Some(pos) = rest.find("gfx.spr(") {
                rest = &rest[pos + "gfx.spr(".len()..];
                if let Some(name) = first_string(rest) {
                    refs.push((rel.clone(), index + 1, name));
                }
            }
            if let Some((key, value)) = line.trim().split_once('=')
                && key.trim() == "asset"
                && let Some(name) = first_string(value.trim())
            {
                refs.push((rel.clone(), index + 1, name));
            }
        }
    }
    refs
}

pub(crate) fn first_string(text: &str) -> Option<String> {
    let text = text.trim_start();
    let quote = text.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &text[1..];
    let end = rest.find(quote)?;
    let value = &rest[..end];
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub(crate) fn collect_luau(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_luau(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("luau") {
            out.push(path);
        }
    }
}
