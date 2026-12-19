//! Mapa de tiles (ENG-07-10): TOML público `maps/<nome>.toml`, mesmos dados e
//! renderização para editor e runtime. Célula 0 = vazia; tile `k >= 1` usa o
//! índice `k-1` do recorte do tileset (`first_index + k - 1`).
use std::path::Path;

use api::{EngineError, TRANSPARENT};
use gfx::{IndexedSprite, Palette};
use serde::{Deserialize, Serialize};

use crate::autotile::{Autotile, mask_for_dirs, rule_warnings};
use crate::meta::{AssetMeta, TilesetMeta};
use crate::meta_check::{tileset_grid, valid_name};

pub const TILEMAP_SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TileMap {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub tileset: String,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub tiles: Vec<u32>,
    /// Tile ids (1-based k) treated as solid by optional collision queries.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub solid: Vec<u32>,
    #[serde(default)]
    pub autotile: Vec<Autotile>,
}

fn default_schema() -> u32 {
    TILEMAP_SCHEMA
}

fn map_err(msg: &str) -> EngineError {
    EngineError::new(
        "E153",
        format!("tilemap inválido: {msg}"),
        "use schema = 1, tileset = \"<asset>\", width/height e tiles (0 = vazio)",
    )
}

/// Validação estrutural (sem precisar do tileset).
pub fn validate_tilemap(map: &TileMap) -> Result<(), EngineError> {
    if map.schema != TILEMAP_SCHEMA {
        return Err(EngineError::new(
            "E153",
            format!(
                "tilemap schema {} incompatível (atual {TILEMAP_SCHEMA})",
                map.schema
            ),
            "use schema = 1 ou migre o mapa",
        ));
    }
    if !valid_name(&map.tileset) {
        return Err(map_err(&format!(
            "nome de tileset inválido: {}",
            map.tileset
        )));
    }
    if map.width == 0 || map.height == 0 {
        return Err(map_err("width/height devem ser > 0"));
    }
    let expected = (map.width as usize)
        .checked_mul(map.height as usize)
        .ok_or_else(|| map_err("dimensões do mapa estouraram"))?;
    if map.tiles.len() != expected {
        return Err(map_err(&format!(
            "tiles tem {} células; esperado {} ({}x{})",
            map.tiles.len(),
            expected,
            map.width,
            map.height
        )));
    }
    let mut solid_ids = std::collections::BTreeSet::new();
    for &tile in &map.solid {
        if tile == 0 || !solid_ids.insert(tile) {
            return Err(map_err("solid lista tile 0 ou id repetido"));
        }
    }
    let mut names = std::collections::BTreeSet::new();
    for autotile in &map.autotile {
        if !valid_name(&autotile.name) || !names.insert(autotile.name.as_str()) {
            return Err(map_err(&format!(
                "autotile inválido/duplicado: {}",
                autotile.name
            )));
        }
        let mut masks = std::collections::BTreeSet::new();
        for rule in &autotile.rules {
            let mask = mask_for_dirs(&rule.neighbors)?;
            if !masks.insert(mask) {
                return Err(map_err(&format!(
                    "autotile '{}' repete a mesma vizinhança",
                    autotile.name
                )));
            }
        }
    }
    Ok(())
}

/// Tiles disponíveis no recorte (k de 1..=count).
pub fn tile_count(sheet_w: u32, sheet_h: u32, meta: &TilesetMeta) -> Result<u32, EngineError> {
    Ok(tileset_grid(meta, sheet_w, sheet_h)?.count())
}

/// Valida o mapa contra o tileset; devolve avisos de autotile incompleto.
pub fn validate_against_tileset(
    map: &TileMap,
    sheet_w: u32,
    sheet_h: u32,
    tileset: &TilesetMeta,
) -> Result<Vec<String>, EngineError> {
    validate_tilemap(map)?;
    let count = tile_count(sheet_w, sheet_h, tileset)?;
    for (index, &tile) in map.tiles.iter().enumerate() {
        if tile > count {
            return Err(map_err(&format!(
                "célula {index} usa tile {tile}, mas o tileset tem {count} tile(s)"
            )));
        }
    }
    for &tile in &map.solid {
        if tile > count {
            return Err(map_err(&format!(
                "solid referencia tile {tile}, mas o tileset tem {count} tile(s)"
            )));
        }
    }
    let mut warnings = Vec::new();
    for autotile in &map.autotile {
        if autotile.base == 0 || autotile.base > count {
            return Err(map_err(&format!(
                "autotile '{}' base {} fora do tileset ({count})",
                autotile.name, autotile.base
            )));
        }
        for rule in &autotile.rules {
            if rule.tile == 0 || rule.tile > count {
                return Err(map_err(&format!(
                    "autotile '{}' variante {} fora do tileset ({count})",
                    autotile.name, rule.tile
                )));
            }
        }
        warnings.extend(rule_warnings(autotile));
    }
    Ok(warnings)
}

impl TileMap {
    pub fn is_solid(&self, cx: i32, cy: i32) -> bool {
        if cx < 0 || cy < 0 || cx as u32 >= self.width || cy as u32 >= self.height {
            return false;
        }
        let tile = self.tiles[(cy as u32 * self.width + cx as u32) as usize];
        tile != 0 && self.solid.contains(&tile)
    }
}

pub fn load_tilemap(path: &Path) -> Result<TileMap, EngineError> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        EngineError::new(
            "E153",
            format!("não consegui ler tilemap {}: {e}", path.display()),
            "crie maps/<nome>.toml ou verifique o caminho",
        )
    })?;
    let map: TileMap = toml::from_str(&text)
        .map_err(|e| map_err(&e.to_string()).at(path.display().to_string(), 0))?;
    validate_tilemap(&map).map_err(|e| e.at(path.display().to_string(), 0))?;
    Ok(map)
}

pub fn render_tilemap(map: &TileMap) -> Result<String, EngineError> {
    validate_tilemap(map)?;
    toml::to_string(map).map_err(|e| map_err(&e.to_string()))
}

/// Carrega `maps/*.toml` em ordem estável e devolve erros por arquivo.
pub fn load_maps_dir(dir: &Path) -> Vec<(String, Result<TileMap, EngineError>)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("toml"))
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            (name, load_tilemap(&path))
        })
        .collect()
}

/// Valida contra o tileset (avisos inclusos) e assa o sprite do mapa.
pub fn bake_validated(
    map: &TileMap,
    tileset_sprite: &IndexedSprite,
    palette: &Palette,
    asset_meta: &AssetMeta,
) -> Result<(IndexedSprite, Vec<String>), EngineError> {
    let meta = asset_meta.tileset.as_ref().ok_or_else(|| {
        map_err(&format!(
            "tileset '{}' sem [tileset] no sidecar",
            map.tileset
        ))
    })?;
    let warnings =
        validate_against_tileset(map, tileset_sprite.width, tileset_sprite.height, meta)?;
    let baked = bake_tilemap(map, tileset_sprite, palette, asset_meta)?;
    Ok((baked, warnings))
}

/// Renderiza o mapa em um sprite indexado (mesmos pixels do runtime).
pub fn bake_tilemap(
    map: &TileMap,
    tileset_sprite: &IndexedSprite,
    palette: &Palette,
    asset_meta: &AssetMeta,
) -> Result<IndexedSprite, EngineError> {
    let meta = asset_meta.tileset.as_ref().ok_or_else(|| {
        map_err(&format!(
            "tileset '{}' sem [tileset] no sidecar",
            map.tileset
        ))
    })?;
    let _ = palette;
    let grid = tileset_grid(meta, tileset_sprite.width, tileset_sprite.height)?;
    let count = grid.count();
    let width = map
        .width
        .checked_mul(meta.tile_width)
        .ok_or_else(|| map_err("largura do mapa estourou"))?;
    let height = map
        .height
        .checked_mul(meta.tile_height)
        .ok_or_else(|| map_err("altura do mapa estourou"))?;
    let mut pixels = vec![TRANSPARENT; (width as usize) * (height as usize)];
    for cy in 0..map.height {
        for cx in 0..map.width {
            let tile = map.tiles[(cy * map.width + cx) as usize];
            if tile == 0 {
                continue;
            }
            if tile > count {
                return Err(map_err(&format!("tile {tile} fora do tileset")));
            }
            let (sx, sy, tw, th) = grid.tile_rect(meta, tile - 1)?;
            for ty in 0..th {
                for tx in 0..tw {
                    let src = ((sy + ty) * tileset_sprite.width + sx + tx) as usize;
                    let color = tileset_sprite.pixels[src];
                    if color == TRANSPARENT {
                        continue;
                    }
                    let dst = ((cy * th + ty) * width + cx * tw + tx) as usize;
                    pixels[dst] = color;
                }
            }
        }
    }
    Ok(IndexedSprite {
        width,
        height,
        pixels,
    })
}
