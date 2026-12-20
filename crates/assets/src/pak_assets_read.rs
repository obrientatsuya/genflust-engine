//! Lazy .pak asset registry reconstruction (split from pak_assets.rs for R1).
use std::sync::Arc;

use api::EngineError;
use gfx::IndexedSprite;
use pak::Pak;

use crate::atlas;
use crate::meta::AssetMeta;
use crate::meta_bin;
use crate::registry_maps::MapRuntime;
use crate::{NavGrid, Registry};

pub(crate) const ASSETS_INDEX_ENTRY: &str = "assets.bin";
pub(crate) const ATLAS_ENTRY: &str = "atlas.bin";

#[derive(Clone, Copy)]
struct LazyRect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

pub(crate) struct LazyAtlas {
    pak: Arc<Pak>,
    rects: Vec<Option<LazyRect>>,
    loaded: Vec<bool>,
    atlas: Option<Vec<u8>>,
    atlas_width: u32,
    loads: usize,
}

fn err(msg: impl AsRef<str>) -> EngineError {
    EngineError::new(
        "E178",
        format!("?ndice de assets inv?lido: {}", msg.as_ref()),
        "reconstrua o pak com engine build",
    )
}

fn decode_map_runtime(bytes: &[u8]) -> Result<Option<MapRuntime>, EngineError> {
    if bytes.len() < 8 || &bytes[..4] != b"GMAP" {
        return Err(err("map runtime sem magic"));
    }
    let word = |at: usize| -> Result<u32, EngineError> {
        bytes
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .ok_or_else(|| err("map runtime truncado"))
    };
    let tile_w = word(4)?;
    let tile_h = word(8)?;
    let width = word(12)?;
    let height = word(16)?;
    let bits_len = word(20)? as usize;
    let bits = bytes
        .get(24..24 + bits_len)
        .ok_or_else(|| err("solid truncado"))?;
    if tile_w == 0 || width == 0 || height == 0 {
        return Ok(None);
    }
    let n = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| err("mapa grande demais"))?;
    if bits_len != n.div_ceil(8) {
        return Err(err("solid com tamanho divergente"));
    }
    let mut solid = Vec::with_capacity(n);
    for i in 0..n {
        solid.push(bits[i / 8] & (1 << (i % 8)) != 0);
    }
    Ok(Some(MapRuntime {
        grid: NavGrid {
            width,
            height,
            solid,
        },
        tile_w: tile_w as i32,
        tile_h: tile_h as i32,
    }))
}

/// Rebuilds a registry backed by a pak: parses only the index upfront, marks
/// every sprite as a lazy atlas rect, and resolves metadata without parsing
/// TOML. The atlas entry loads on first `resolve_or_placeholder`/`resolve_frame`/
/// `resolve_map`.
pub fn registry_from_pak(pak: Arc<Pak>) -> Result<Registry, EngineError> {
    let bytes = pak.entry(ASSETS_INDEX_ENTRY)?;
    if bytes.len() < 10 || &bytes[..4] != b"GAID" {
        return Err(err("magic ausente"));
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != 1 {
        return Err(err(format!("versão {version}")));
    }
    let count = u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]) as usize;
    if count > 65536 {
        return Err(err("entradas demais"));
    }
    let mut registry = Registry::new();
    let mut pos = 10usize;
    let mut rects: Vec<Option<LazyRect>> = Vec::with_capacity(count);
    for _ in 0..count {
        let kind = *bytes.get(pos).ok_or_else(|| err("truncado"))?;
        pos += 1;
        let name_len = bytes
            .get(pos..pos + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
            .ok_or_else(|| err("nome truncado"))?;
        pos += 2;
        let name = std::str::from_utf8(
            bytes
                .get(pos..pos + name_len)
                .ok_or_else(|| err("nome truncado"))?,
        )
        .map_err(|_| err("nome UTF-8"))?
        .to_string();
        pos += name_len;
        let word = |at: &mut usize| -> Result<u32, EngineError> {
            let b = bytes.get(*at..*at + 4).ok_or_else(|| err("truncado"))?;
            *at += 4;
            Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        let width = word(&mut pos)?;
        let height = word(&mut pos)?;
        let x = word(&mut pos)?;
        let y = word(&mut pos)?;
        let meta_len = word(&mut pos)? as usize;
        let meta_bytes = bytes
            .get(pos..pos + meta_len)
            .ok_or_else(|| err("meta truncada"))?;
        pos += meta_len;
        let index = registry.sprites.len() as u32;
        if width == 0
            || height == 0
            || width > atlas::MAX_ATLAS_DIM
            || height > atlas::MAX_ATLAS_DIM
        {
            return Err(err(format!("dimensões inválidas para '{name}'")));
        }
        registry.sprites.push(IndexedSprite {
            width,
            height,
            pixels: Vec::new(),
        });
        rects.push(Some(LazyRect {
            x,
            y,
            w: width,
            h: height,
        }));
        if kind == 0 {
            registry.names.insert(name.clone(), index);
            let meta = meta_bin::decode(meta_bytes)
                .map_err(|e| EngineError::new(e.code, format!("{}: {name}", e.msg), e.fix))?;
            if meta != AssetMeta::default() {
                registry.meta.insert(name, meta);
            }
        } else if kind == 1 {
            registry.maps.insert(name.clone(), index);
            if let Some(runtime) = decode_map_runtime(meta_bytes)? {
                registry.tilemaps.insert(name, runtime);
            }
        } else {
            return Err(err(format!("kind desconhecido: {kind}")));
        }
    }
    if pos != bytes.len() {
        return Err(err("bytes sobrando no índice"));
    }
    registry.lazy = Some(LazyAtlas {
        pak,
        rects,
        loaded: vec![false; count],
        atlas: None,
        atlas_width: 0,
        loads: 0,
    });
    Ok(registry)
}

impl Registry {
    pub(crate) fn ensure_lazy_loaded(&mut self, index: u32) -> Result<(), EngineError> {
        let idx = index as usize;
        let Some(rect) = self
            .lazy
            .as_ref()
            .and_then(|l| l.rects.get(idx).copied().flatten())
        else {
            return Ok(());
        };
        if self.lazy.as_ref().is_some_and(|l| l.loaded[idx]) {
            return Ok(());
        }
        self.load_lazy_atlas()?;
        let Some(lazy) = self.lazy.as_mut() else {
            return Ok(());
        };
        let atlas_bytes = lazy
            .atlas
            .as_ref()
            .ok_or_else(|| err("atlas não carregado"))?;
        let aw = lazy.atlas_width as usize;
        let ah = atlas_bytes.len() / aw.max(1);
        let right = rect.x as usize + rect.w as usize;
        let bottom = rect.y as usize + rect.h as usize;
        if right > aw || bottom > ah {
            return Err(err("sprite fora do atlas"));
        }
        let mut pixels = Vec::with_capacity(rect.w as usize * rect.h as usize);
        for row in 0..rect.h as usize {
            let start = (rect.y as usize + row) * aw + rect.x as usize;
            pixels.extend_from_slice(&atlas_bytes[start..start + rect.w as usize]);
        }
        self.sprites[idx].pixels = pixels;
        lazy.loaded[idx] = true;
        lazy.loads += 1;
        Ok(())
    }

    fn load_lazy_atlas(&mut self) -> Result<(), EngineError> {
        let Some(lazy) = self.lazy.as_ref() else {
            return Ok(());
        };
        if lazy.atlas.is_some() {
            return Ok(());
        }
        let bytes = lazy.pak.entry(ATLAS_ENTRY)?;
        let (width, _height, pixels) = atlas::decode_pixels(&bytes)?;
        if let Some(lazy) = self.lazy.as_mut() {
            lazy.atlas = Some(pixels);
            lazy.atlas_width = width;
        }
        Ok(())
    }

    /// Lazily loaded sprite count and whether the atlas entry was read.
    pub fn lazy_stats(&self) -> Option<(usize, bool)> {
        self.lazy.as_ref().map(|l| (l.loads, l.atlas.is_some()))
    }

    /// Frees pixel payloads of lazy sprites (lifecycle/eviction); metadata,
    /// names and map grids remain valid and pixels reload on next use.
    pub fn evict_lazy_pixels(&mut self) -> usize {
        let Some(lazy) = self.lazy.as_mut() else {
            return 0;
        };
        let mut freed = 0;
        for (idx, loaded) in lazy.loaded.iter_mut().enumerate() {
            if *loaded {
                self.sprites[idx].pixels.clear();
                *loaded = false;
                freed += 1;
            }
        }
        lazy.atlas = None;
        lazy.loads = 0;
        freed
    }
}
