//! Asset registry: indexed sprites, placeholders, sidecar metadata, tilemaps
//! and optional collision/navigation queries over baked maps.
use std::collections::HashMap;
use std::path::Path;

use api::EngineError;
use gfx::{IndexedSprite, Palette};

use crate::load_png;
use crate::meta::AssetMeta;
use crate::meta_io::load_sidecar;
/// Registro de sprites: índice estável por asset (usado pelos comandos).
#[derive(Default)]
pub struct Registry {
    pub(crate) sprites: Vec<IndexedSprite>,
    pub(crate) names: HashMap<String, u32>,
    /// Placeholder por nome ausente: resolvido UMA vez, reusado depois
    /// (loop de gameplay não reconverte/cria placeholder por frame).
    placeholders: HashMap<String, u32>,
    /// Metadados TOML por nome (sidecar ao lado do PNG).
    pub(crate) meta: HashMap<String, AssetMeta>,
    /// Sprites derivados de `maps/*.toml` (não aparecem em `engine assets`).
    pub(crate) maps: HashMap<String, u32>,
    /// Solid grid + tile size of maps for optional tile collision/navigation.
    pub(crate) tilemaps: HashMap<String, crate::registry_maps::MapRuntime>,
    /// Frames recortados sob demanda para `gfx.anim` (cache por asset/frame).
    pub(crate) frames: HashMap<(String, u32), u32>,
    /// Backing `.pak` lazy atlas (None for source projects).
    pub(crate) lazy: Option<crate::pak_assets_read::LazyAtlas>,
}

impl Registry {
    /// Índice de um asset por nome (None = ainda não carregado).
    pub fn resolve(&self, name: &str) -> Option<u32> {
        self.names.get(name).copied()
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// Frame avaliado pelo mesmo `sample_animation` do editor, recortado da
    /// tira horizontal do PNG (cache por asset/frame; determinístico).
    pub fn resolve_frame(
        &mut self,
        name: &str,
        animation: Option<&str>,
        tick: u64,
    ) -> Result<u32, EngineError> {
        let Some(base_index) = self.resolve(name) else {
            return Err(EngineError::new(
                "E151",
                format!("asset não encontrado para animação: {name}"),
                format!("crie assets/{name}.png + sidecar ou use engine art todo {name}"),
            ));
        };
        self.ensure_lazy_loaded(base_index)?;
        let mut meta = self.meta.get(name).cloned().unwrap_or_default();
        crate::meta::normalise_meta(&mut meta);
        let sample = crate::animation::sample_animation(&meta, animation, tick)?;
        let frame = sample.frame;
        let frames = meta.frames.max(1);
        let base = self.sprites[base_index as usize].clone();
        if frame == 0
            && (frames == 1 || (meta.frame_width.is_none() && !base.width.is_multiple_of(frames)))
        {
            return Ok(base_index);
        }
        let (fw, fh) = match (meta.frame_width, meta.frame_height) {
            (Some(w), Some(h)) => (w, h),
            _ if frames > 1 && base.width.is_multiple_of(frames) => {
                (base.width / frames, base.height)
            }
            _ => {
                if frame == 0 {
                    return Ok(base_index);
                }
                return Err(EngineError::new(
                    "E148",
                    format!("asset '{name}' sem frame_width/frame_height para recortar frames"),
                    "salve o asset pelo editor (tira horizontal) ou declare frame_width/frame_height",
                ));
            }
        };
        if (fw as usize) * frames as usize != base.width as usize || fh != base.height {
            return Err(EngineError::new(
                "E148",
                format!("PNG de '{name}' não bate com frame_width/height × frames"),
                "regrave o PNG/sidecar pelo editor",
            ));
        }
        let key = (name.to_string(), frame);
        if let Some(&cached) = self.frames.get(&key) {
            return Ok(cached);
        }
        let mut pixels = Vec::with_capacity((fw * fh) as usize);
        for y in 0..fh {
            let row = (y * base.width + frame * fw) as usize;
            pixels.extend_from_slice(&base.pixels[row..row + fw as usize]);
        }
        let index = self.sprites.len() as u32;
        self.sprites.push(IndexedSprite {
            width: fw,
            height: fh,
            pixels,
        });
        self.frames.insert(key, index);
        Ok(index)
    }

    /// Índice real ou de placeholder: nome ausente NUNCA é erro silencioso
    /// (R18) — devolve placeholder + o nome para rótulo (§4.8).
    pub fn resolve_or_placeholder(&mut self, name: &str) -> (u32, Option<String>) {
        match self.try_resolve_or_placeholder(name) {
            Ok(result) => result,
            Err(_) => {
                // Contract callers without Result get a stable placeholder;
                // bindings use `try_resolve_or_placeholder` to surface E178.
                if let Some(i) = self.placeholders.get(name) {
                    return (*i, Some(name.to_string()));
                }
                let sprite = IndexedSprite::placeholder8(name);
                let index = self.sprites.len() as u32;
                self.sprites.push(sprite);
                self.placeholders.insert(name.to_string(), index);
                (index, Some(name.to_string()))
            }
        }
    }

    /// Fallible variant used by Lua bindings so corrupt/missing atlas data is
    /// reported (E174/E178) instead of falling back silently (R18).
    pub fn try_resolve_or_placeholder(
        &mut self,
        name: &str,
    ) -> Result<(u32, Option<String>), EngineError> {
        if let Some(i) = self.resolve(name) {
            self.ensure_lazy_loaded(i)?;
            return Ok((i, None));
        }
        if let Some(i) = self.placeholders.get(name) {
            return Ok((*i, Some(name.to_string())));
        }
        let sprite = IndexedSprite::placeholder8(name);
        let index = self.sprites.len() as u32;
        self.sprites.push(sprite);
        self.placeholders.insert(name.to_string(), index);
        Ok((index, Some(name.to_string())))
    }

    pub fn sprite(&self, index: u32) -> Option<&IndexedSprite> {
        self.sprites.get(index as usize)
    }

    pub fn sprites(&self) -> &[IndexedSprite] {
        &self.sprites
    }

    /// Nomes conhecidos (para `check`: referência não-placeholder), em ordem
    /// estável (HashMap não garante ordem; R7).
    pub fn known(&self) -> impl Iterator<Item = &str> {
        let mut names: Vec<&str> = self.names.keys().map(String::as_str).collect();
        names.sort_unstable();
        names.into_iter()
    }

    /// Metadados do sidecar; assets sem TOML ganham defaults.
    pub fn meta(&self, name: &str) -> Option<&AssetMeta> {
        self.meta.get(name)
    }

    /// Nomes reais em ordem estável (para `engine assets`).
    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.names.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }

    /// Carrega `assets/*.png` de um diretório. Devolve **todos** os erros por
    /// arquivo (corrompido/ilegível) — o chamador decide agregar (check) ou
    /// falhar no primeiro (runtime).
    pub fn load_dir(
        &mut self,
        dir: &Path,
        palette: &Palette,
    ) -> Result<Vec<EngineError>, EngineError> {
        let mut errors = Vec::new();
        let entries = std::fs::read_dir(dir).map_err(|e| {
            EngineError::new(
                "E100",
                format!("não consegui ler {}: {e}", dir.display()),
                "crie a pasta assets/ ou corrija o caminho em engine.toml",
            )
        })?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("png") {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            match load_png(&path, palette) {
                Ok(sprite) => {
                    self.add(name, sprite);
                    match load_sidecar(&path) {
                        Ok(Some(meta)) => {
                            self.meta.insert(name.to_string(), meta);
                        }
                        Ok(None) => {}
                        Err(e) => errors.push(e),
                    }
                }
                Err(e) => errors.push(e.at(path.display().to_string(), 0)),
            }
        }
        Ok(errors)
    }

    fn add(&mut self, name: &str, sprite: IndexedSprite) -> u32 {
        let index = self.sprites.len() as u32;
        self.sprites.push(sprite);
        self.names.insert(name.to_string(), index);
        index
    }
}

impl api::AssetLoader for Registry {
    fn resolve(&self, name: &str) -> Option<u32> {
        Registry::resolve(self, name)
    }

    fn sprite(&self, index: u32) -> Option<&api::Sprite> {
        Registry::sprite(self, index)
    }

    fn sprites(&self) -> &[api::Sprite] {
        Registry::sprites(self)
    }

    fn resolve_or_placeholder(&mut self, name: &str) -> (u32, Option<String>) {
        Registry::resolve_or_placeholder(self, name)
    }
}
