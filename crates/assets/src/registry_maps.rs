//! Tilemap/navigation queries and atomic sidecar metadata reloads for the
//! asset registry (kept separate from the core registry for R1).
use std::collections::HashMap;
use std::path::Path;

use api::EngineError;
use gfx::Palette;

use crate::meta::AssetMeta;
use crate::tilemap::load_maps_dir;
use crate::{NavGrid, NavRequest, Registry};

pub(crate) struct MapRuntime {
    pub(crate) grid: NavGrid,
    pub(crate) tile_w: i32,
    pub(crate) tile_h: i32,
}

impl Registry {
    /// Índice de um tilemap assado em `load_maps`.
    pub fn resolve_map(&mut self, name: &str) -> Result<Option<u32>, EngineError> {
        let Some(index) = self.maps.get(name).copied() else {
            return Ok(None);
        };
        self.ensure_lazy_loaded(index)?;
        Ok(Some(index))
    }

    /// Optional tile collision query: solid tile at world pixel (px, py).
    pub fn tile_solid(&self, map: &str, px: i32, py: i32) -> bool {
        let Some(runtime) = self.tilemaps.get(map) else {
            return false;
        };
        if px < 0 || py < 0 || runtime.tile_w <= 0 || runtime.tile_h <= 0 {
            return false;
        }
        let cx = px / runtime.tile_w;
        let cy = py / runtime.tile_h;
        if cx < 0 || cy < 0 || cx as u32 >= runtime.grid.width || cy as u32 >= runtime.grid.height {
            return false;
        }
        runtime.grid.is_solid(cx, cy)
    }

    pub fn find_path(
        &self,
        map: &str,
        start: (i32, i32),
        goal: (i32, i32),
        max_nodes: u32,
    ) -> Result<Vec<(i32, i32)>, EngineError> {
        let Some(runtime) = self.tilemaps.get(map) else {
            return Err(EngineError::new(
                "E153",
                format!("tilemap não encontrado: {map}"),
                "crie maps/<nome>.toml ou confira o nome do mapa",
            ));
        };
        runtime.grid.find_path(start, goal, max_nodes)
    }

    pub fn find_paths(
        &self,
        map: &str,
        requests: &[NavRequest],
        max_nodes: u32,
    ) -> Result<Vec<Vec<(i32, i32)>>, EngineError> {
        let Some(runtime) = self.tilemaps.get(map) else {
            return Err(EngineError::new(
                "E153",
                format!("tilemap não encontrado: {map}"),
                "crie maps/<nome>.toml ou confira o nome do mapa",
            ));
        };
        runtime.grid.find_paths(requests, max_nodes)
    }

    /// Reloads only sidecar metadata (`<asset>.toml`) for loaded sprites,
    /// validating every file before swapping atomically (ENG-06-05-S04).
    /// Invalid metadata keeps the previous registry untouched; cached frame
    /// crops are cleared so removed frames can never be read out of bounds.
    pub fn reload_metadata(&mut self, dir: &Path) -> Result<Vec<String>, EngineError> {
        let mut names: Vec<String> = self.names.keys().cloned().collect();
        names.sort();
        let mut next: HashMap<String, AssetMeta> = HashMap::new();
        let mut changed = Vec::new();
        for name in names {
            let png = dir.join(format!("{name}.png"));
            let meta = crate::meta_io::load_sidecar(&png)?;
            if let Some(meta) = meta {
                if self.meta.get(&name) != Some(&meta) {
                    changed.push(name.clone());
                }
                next.insert(name, meta);
            } else if self.meta.contains_key(&name) {
                changed.push(name.clone());
            }
        }
        self.meta = next;
        self.frames.clear();
        Ok(changed)
    }

    /// Carrega e valida `maps/*.toml`, assando cada mapa em sprite indexado.
    pub fn load_maps(&mut self, dir: &Path, palette: &Palette) -> Vec<EngineError> {
        let mut errors = Vec::new();
        for (name, result) in load_maps_dir(dir) {
            let map = match result {
                Ok(map) => map,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            };
            let Some(tileset_index) = self.resolve(&map.tileset) else {
                errors.push(
                    EngineError::new(
                        "E153",
                        format!(
                            "tilemap '{name}' referencia tileset inexistente: {}",
                            map.tileset
                        ),
                        "crie assets/<tileset>.png com [tileset] no sidecar ou corrija maps/*.toml",
                    )
                    .at(format!("maps/{name}.toml"), 0),
                );
                continue;
            };
            let tileset_sprite = self.sprites[tileset_index as usize].clone();
            let asset_meta = self.meta.get(&map.tileset).cloned().unwrap_or_default();
            match crate::tilemap::bake_validated(&map, &tileset_sprite, palette, &asset_meta) {
                Ok((baked, _warnings)) => {
                    let index = self.sprites.len() as u32;
                    self.sprites.push(baked);
                    if let Some(meta) = asset_meta.tileset.as_ref() {
                        self.tilemaps.insert(
                            name.clone(),
                            MapRuntime {
                                grid: NavGrid::from_map(&map),
                                tile_w: meta.tile_width as i32,
                                tile_h: meta.tile_height as i32,
                            },
                        );
                    }
                    self.maps.insert(name, index);
                }
                Err(e) => errors.push(e.at(format!("maps/{name}.toml"), 0)),
            }
        }
        errors
    }
}
