//! Editor de tilemap/autotile (ENG-07-10): usa os mesmos tipos/validação
//! (`assets::TileMap`) que o runtime; salva em `maps/<nome>.toml` atomicamente.
use std::path::{Path, PathBuf};

use api::EngineError;
use assets::{
    AssetMeta, TILEMAP_SCHEMA, TileMap, load_sidecar, load_tilemap, png_dimensions, render_tilemap,
    resolve_or_base, tile_count, validate_against_tileset, validate_tilemap,
};

use crate::save::write_atomic;

#[derive(Debug, Clone)]
pub struct TileMapSession {
    pub root: PathBuf,
    pub name: String,
    pub map: TileMap,
    pub warnings: Vec<String>,
}

impl TileMapSession {
    /// Abre `maps/<name>.toml` já validado estruturalmente.
    pub fn open(root: &Path, name: &str) -> Result<Self, EngineError> {
        if !assets::valid_name(name) || name.is_empty() {
            return Err(EngineError::new(
                "E153",
                format!("nome de mapa inválido: {name:?}"),
                "use lower_snake_case sem espaços",
            ));
        }
        let path = root.join("maps").join(format!("{name}.toml"));
        let map = load_tilemap(&path)?;
        Ok(Self {
            root: root.to_path_buf(),
            name: name.to_string(),
            map,
            warnings: Vec::new(),
        })
    }

    /// Cria um mapa novo (células vazias) para um tileset existente.
    pub fn create(
        root: &Path,
        name: &str,
        tileset: &str,
        width: u32,
        height: u32,
    ) -> Result<Self, EngineError> {
        if !assets::valid_name(name) || name.is_empty() {
            return Err(EngineError::new(
                "E153",
                format!("nome de mapa inválido: {name:?}"),
                "use lower_snake_case sem espaços",
            ));
        }
        let len = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| EngineError::new("E153", "mapa grande demais", "reduza width/height"))?;
        if len == 0 || len > 4_000_000 {
            return Err(EngineError::new(
                "E153",
                format!("dimensões de mapa inválidas: {width}x{height}"),
                "use width/height > 0 (limite do editor: 4M células)",
            ));
        }
        let session = Self {
            root: root.to_path_buf(),
            name: name.to_string(),
            map: TileMap {
                schema: TILEMAP_SCHEMA,
                tileset: tileset.to_string(),
                width,
                height,
                tiles: vec![0; len],
                autotile: Vec::new(),
            },
            warnings: Vec::new(),
        };
        // Falha cedo se tileset não existe/sem recorte.
        session.tileset_count()?;
        validate_tilemap(&session.map)?;
        Ok(session)
    }

    pub fn path(&self) -> PathBuf {
        self.root.join("maps").join(format!("{}.toml", self.name))
    }

    pub fn tileset_count(&self) -> Result<u32, EngineError> {
        let (meta, w, h) = tileset_info(&self.root, &self.map.tileset)?;
        tile_count(w, h, &meta)
    }

    pub fn paint_cell(&mut self, x: u32, y: u32, tile: u32) -> Result<(), EngineError> {
        if x >= self.map.width || y >= self.map.height {
            return Err(EngineError::new(
                "E153",
                format!(
                    "célula ({x},{y}) fora do mapa {}x{}",
                    self.map.width, self.map.height
                ),
                "use coordenadas dentro do mapa",
            ));
        }
        let count = self.tileset_count()?;
        if tile > count {
            return Err(EngineError::new(
                "E153",
                format!("tile {tile} não existe no tileset (0..{count})"),
                "use 0 para vazio ou um índice de tile do recorte",
            ));
        }
        let idx = (y * self.map.width + x) as usize;
        self.map.tiles[idx] = tile;
        Ok(())
    }

    pub fn erase_cell(&mut self, x: u32, y: u32) -> Result<(), EngineError> {
        self.paint_cell(x, y, 0)
    }

    /// Pinta com autotile e recalcula a vizinhança afetada (3x3).
    /// Devolve avisos de regras ausentes (mesma vizinhança = mesma variante).
    pub fn paint_autotile(
        &mut self,
        x: u32,
        y: u32,
        autotile_name: &str,
    ) -> Result<Vec<String>, EngineError> {
        if x >= self.map.width || y >= self.map.height {
            return Err(EngineError::new(
                "E153",
                format!("célula ({x},{y}) fora do mapa"),
                "use coordenadas dentro do mapa",
            ));
        }
        let count = self.tileset_count()?;
        let autotile = self
            .map
            .autotile
            .iter()
            .find(|a| a.name == autotile_name)
            .cloned()
            .ok_or_else(|| {
                EngineError::new(
                    "E153",
                    format!("autotile não encontrado: {autotile_name}"),
                    "declare [[autotile]] em maps/<nome>.toml",
                )
            })?;
        if autotile.base == 0 || autotile.base > count {
            return Err(EngineError::new(
                "E153",
                format!(
                    "autotile '{}' base {} fora do tileset",
                    autotile.name, autotile.base
                ),
                "use tile base existente no tileset",
            ));
        }
        let mut members: Vec<u32> = vec![autotile.base];
        members.extend(autotile.rules.iter().map(|r| r.tile));
        let idx = (y * self.map.width + x) as usize;
        self.map.tiles[idx] = autotile.base;
        let mut warnings = Vec::new();
        let min_x = x.saturating_sub(1);
        let max_x = (x + 1).min(self.map.width - 1);
        let min_y = y.saturating_sub(1);
        let max_y = (y + 1).min(self.map.height - 1);
        for cy in min_y..=max_y {
            for cx in min_x..=max_x {
                let cidx = (cy * self.map.width + cx) as usize;
                if (cx, cy) != (x, y) && !members.contains(&self.map.tiles[cidx]) {
                    continue;
                }
                let mask = neighbor_mask(&self.map, cx, cy, &members);
                let (variant, matched) = resolve_or_base(&autotile, mask);
                self.map.tiles[cidx] = variant;
                if !matched {
                    let warning = format!(
                        "autotile '{}': vizinhança sem regra em ({cx},{cy}); usado base {}",
                        autotile.name, autotile.base
                    );
                    if !warnings.contains(&warning) {
                        warnings.push(warning);
                    }
                }
            }
        }
        self.warnings = warnings.clone();
        Ok(warnings)
    }

    pub fn validate(&self) -> Result<Vec<String>, EngineError> {
        let (meta, w, h) = tileset_info(&self.root, &self.map.tileset)?;
        validate_against_tileset(&self.map, w, h, &meta)
    }

    /// Valida e grava o TOML atomicamente; retorna avisos de autotile incompleto.
    pub fn save(&mut self) -> Result<Vec<String>, EngineError> {
        let warnings = self.validate()?;
        let text = render_tilemap(&self.map)?;
        write_atomic(&self.path(), text.as_bytes())?;
        self.warnings = warnings.clone();
        Ok(warnings)
    }
}

fn neighbor_mask(map: &TileMap, x: u32, y: u32, members: &[u32]) -> u8 {
    let checks = [
        (Some(x), y.checked_sub(1), 1u8),
        (x.checked_add(1), Some(y), 2),
        (Some(x), y.checked_add(1), 4),
        (x.checked_sub(1), Some(y), 8),
    ];
    let mut mask = 0u8;
    for (nx, ny, bit) in checks {
        let (Some(nx), Some(ny)) = (nx, ny) else {
            continue;
        };
        if nx >= map.width || ny >= map.height {
            continue;
        }
        let tile = map.tiles[(ny * map.width + nx) as usize];
        if members.contains(&tile) {
            mask |= bit;
        }
    }
    mask
}

fn tileset_info(
    root: &Path,
    tileset: &str,
) -> Result<(assets::TilesetMeta, u32, u32), EngineError> {
    let png = root.join("assets").join(format!("{tileset}.png"));
    if !png.is_file() {
        return Err(EngineError::new(
            "E153",
            format!("tileset não encontrado: assets/{tileset}.png"),
            "crie o PNG/sidecar do tileset ou corrija tileset em maps/<nome>.toml",
        ));
    }
    let (w, h) = png_dimensions(&png)?;
    let meta: AssetMeta = load_sidecar(&png)?.unwrap_or_default();
    let ts = meta.tileset.ok_or_else(|| {
        EngineError::new(
            "E153",
            format!("tileset '{tileset}' sem [tileset] no sidecar"),
            "defina tile_width/tile_height/margins no sidecar do tileset",
        )
    })?;
    Ok((ts, w, h))
}
