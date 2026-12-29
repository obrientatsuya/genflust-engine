//! `.pak` asset export (atlas + binary metadata with resolved names) and lazy
//! runtime reconstruction (ENG-10-01-S03, ENG-10-02-S03): the registry knows
//! names/dimensions from `assets.bin` without touching pixels; the atlas entry
//! is loaded on first sprite/map use and checked for bounds.
use api::EngineError;

use crate::Registry;
use crate::atlas;
use crate::meta_bin;

pub struct PackAssets {
    pub index: Vec<u8>,
    pub atlas: Vec<u8>,
}

fn err(msg: impl AsRef<str>) -> EngineError {
    EngineError::new(
        "E178",
        format!("índice de assets inválido: {}", msg.as_ref()),
        "reconstrua o pak com engine build",
    )
}

fn push_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u16).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

/// Encodes the current registry into deterministic `assets.bin` + `atlas.bin`.
pub fn export(registry: &Registry) -> Result<PackAssets, EngineError> {
    let mut names: Vec<String> = registry.names().into_iter().map(str::to_string).collect();
    names.sort();
    let mut map_names: Vec<String> = registry.maps.keys().cloned().collect();
    map_names.sort();
    let mut items: Vec<(String, u32, u32, Vec<u8>)> = Vec::new();
    for name in &names {
        let idx = registry.names[name] as usize;
        let s = &registry.sprites[idx];
        items.push((name.clone(), s.width, s.height, s.pixels.clone()));
    }
    for name in &map_names {
        let idx = registry.maps[name] as usize;
        let s = &registry.sprites[idx];
        items.push((name.clone(), s.width, s.height, s.pixels.clone()));
    }
    let packed = atlas::build(&items)?;
    let rect_by_name: std::collections::BTreeMap<&str, &atlas::AtlasRect> = packed
        .rects
        .iter()
        .map(|rect| (rect.name.as_str(), rect))
        .collect();
    let mut index = Vec::new();
    index.extend_from_slice(b"GAID");
    index.extend_from_slice(&1u16.to_le_bytes());
    index.extend_from_slice(&(items.len() as u32).to_le_bytes());
    for (i, (name, w, h, _)) in items.iter().enumerate() {
        let rect = rect_by_name
            .get(name.as_str())
            .ok_or_else(|| err(format!("atlas sem rect para '{name}'")))?;
        let is_map = i >= names.len();
        index.push(u8::from(is_map));
        push_str(&mut index, name);
        for value in [*w, *h, rect.x, rect.y] {
            index.extend_from_slice(&value.to_le_bytes());
        }
        let meta_bytes = if is_map {
            encode_map_runtime(registry, name)
        } else {
            let meta = registry.meta.get(name).cloned().unwrap_or_default();
            meta_bin::encode(&meta)
        };
        index.extend_from_slice(&(meta_bytes.len() as u32).to_le_bytes());
        index.extend_from_slice(&meta_bytes);
    }
    Ok(PackAssets {
        index,
        atlas: atlas::encode(&packed),
    })
}

fn encode_map_runtime(registry: &Registry, name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"GMAP");
    match registry.tilemaps.get(name) {
        Some(runtime) => {
            let grid = &runtime.grid;
            for v in [
                runtime.tile_w as u32,
                runtime.tile_h as u32,
                grid.width,
                grid.height,
            ] {
                out.extend_from_slice(&v.to_le_bytes());
            }
            let mut bits = vec![0u8; grid.solid.len().div_ceil(8)];
            for (i, solid) in grid.solid.iter().enumerate() {
                if *solid {
                    bits[i / 8] |= 1 << (i % 8);
                }
            }
            out.extend_from_slice(&(bits.len() as u32).to_le_bytes());
            out.extend_from_slice(&bits);
        }
        None => {
            for _ in 0..4 {
                out.extend_from_slice(&0u32.to_le_bytes());
            }
            out.extend_from_slice(&0u32.to_le_bytes());
        }
    }
    out
}
