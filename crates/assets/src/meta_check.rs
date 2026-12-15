//! Validação de metadados e recorte de tileset (fonte única assets/editor/check).
use api::EngineError;

use crate::meta::{AssetMeta, Slice, TilesetMeta};

/// Grade de tiles dentro do PNG (margens externas + espaçamento + first_index).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TilesetGrid {
    pub cols: u32,
    pub rows: u32,
    pub start: u32,
}

impl TilesetGrid {
    pub fn total(&self) -> u32 {
        self.cols.saturating_mul(self.rows)
    }

    pub fn count(&self) -> u32 {
        self.total().saturating_sub(self.start)
    }

    /// Retângulo de um índice de tile 0-based a partir de `first_index`.
    pub fn tile_rect(
        &self,
        meta: &TilesetMeta,
        index: u32,
    ) -> Result<(u32, u32, u32, u32), EngineError> {
        let slot = self
            .start
            .checked_add(index)
            .ok_or_else(|| crop_err("índice de tile estourou"))?;
        if slot >= self.total() {
            return Err(crop_err(&format!("tile {index} fora do recorte")));
        }
        let col = slot % self.cols;
        let row = slot / self.cols;
        let x = meta.margin_x + col * (meta.tile_width + meta.spacing);
        let y = meta.margin_y + row * (meta.tile_height + meta.spacing);
        Ok((x, y, meta.tile_width, meta.tile_height))
    }
}

pub fn crop_err(msg: &str) -> EngineError {
    EngineError::new(
        "E153",
        format!("recorte de tileset inválido: {msg}"),
        "ajuste tileset.tile_width/tile_height/margins/spacing/first_index ao PNG",
    )
}

/// Calcula a grade do tileset e valida limites contra o PNG.
pub fn tileset_grid(
    meta: &TilesetMeta,
    sheet_w: u32,
    sheet_h: u32,
) -> Result<TilesetGrid, EngineError> {
    if meta.tile_width == 0 || meta.tile_height == 0 {
        return Err(crop_err("tile_width/tile_height devem ser > 0"));
    }
    let usable_w = sheet_w
        .checked_sub(meta.margin_x.saturating_mul(2))
        .ok_or_else(|| crop_err("margem horizontal maior que o PNG"))?;
    let usable_h = sheet_h
        .checked_sub(meta.margin_y.saturating_mul(2))
        .ok_or_else(|| crop_err("margem vertical maior que o PNG"))?;
    if usable_w < meta.tile_width || usable_h < meta.tile_height {
        return Err(crop_err("tile maior que a área útil do PNG"));
    }
    let col_step = meta.tile_width.saturating_add(meta.spacing).max(1);
    let row_step = meta.tile_height.saturating_add(meta.spacing).max(1);
    let cols = (usable_w - meta.tile_width) / col_step + 1;
    let rows = (usable_h - meta.tile_height) / row_step + 1;
    let total = cols.saturating_mul(rows);
    if total == 0 || meta.first_index >= total {
        return Err(crop_err("first_index além da grade de tiles"));
    }
    Ok(TilesetGrid {
        cols,
        rows,
        start: meta.first_index,
    })
}

fn meta_err(msg: &str) -> EngineError {
    EngineError::new(
        "E148",
        format!("sidecar inválido: {msg}"),
        "use frames/fps/pivot/hitbox/tags, [[animation]], [[layer]], [[socket]], [[slice]], [[ramp]], [[timeline]] ou [tileset]",
    )
}

/// Valida metadados contra as dimensões do sprite.
pub fn validate_meta(meta: &AssetMeta, width: u32, height: u32) -> Result<(), EngineError> {
    let frames = meta.frames.max(1);
    for animation in &meta.animations {
        if animation.name.is_empty() || animation.to < animation.from || animation.fps == 0 {
            return Err(meta_err(&format!("animação inválida: {}", animation.name)));
        }
        if animation.to >= frames {
            return Err(meta_err(&format!(
                "animação '{}' termina em {} mas o asset tem {frames} frame(s)",
                animation.name, animation.to
            )));
        }
    }
    if !meta.frame_durations.is_empty()
        && (meta.frame_durations.len() as u32 != frames || meta.frame_durations.contains(&0))
    {
        return Err(meta_err("frame_durations precisa de um tick > 0 por frame"));
    }
    unique_names(meta.layers.iter().map(|l| l.name.as_str()), "camada")?;
    for layer in &meta.layers {
        if !valid_name(&layer.name) {
            return Err(meta_err(&format!(
                "nome de camada inválido: {:?}",
                layer.name
            )));
        }
    }
    unique_names(meta.sockets.iter().map(|s| s.name.as_str()), "socket")?;
    for socket in &meta.sockets {
        if socket.name.is_empty() || !socket.x.is_finite() || !socket.y.is_finite() {
            return Err(meta_err(&format!("socket inválido: {}", socket.name)));
        }
    }
    unique_names(meta.slices.iter().map(|s| s.name.as_str()), "slice")?;
    for slice in &meta.slices {
        validate_slice(slice, width, height)?;
    }
    unique_names(meta.ramps.iter().map(|r| r.name.as_str()), "ramp")?;
    for ramp in &meta.ramps {
        if ramp.name.is_empty() || ramp.colors.is_empty() || ramp.colors.iter().any(|&c| c >= 32) {
            return Err(meta_err(&format!("ramp inválida: {}", ramp.name)));
        }
    }
    unique_names(meta.timeline.iter().map(|t| t.name.as_str()), "tag")?;
    for tag in &meta.timeline {
        if tag.name.is_empty() || tag.to < tag.from || tag.to >= frames {
            return Err(meta_err(&format!("tag de timeline inválida: {}", tag.name)));
        }
    }
    if let Some([px, py]) = meta.pivot
        && (!px.is_finite() || !py.is_finite())
    {
        return Err(meta_err("pivô inválido (NaN/infinito)"));
    }
    if let Some([x, y, w, h]) = meta.hitbox
        && (!x.is_finite()
            || !y.is_finite()
            || !w.is_finite()
            || !h.is_finite()
            || w <= 0.0
            || h <= 0.0)
    {
        return Err(meta_err("hitbox inválida (w/h devem ser > 0)"));
    }
    if let Some(tileset) = &meta.tileset {
        tileset_grid(tileset, width, height).map_err(|e| meta_err(&e.msg))?;
    }
    Ok(())
}

pub fn validate_slice(slice: &Slice, width: u32, height: u32) -> Result<(), EngineError> {
    if slice.name.is_empty() || slice.w == 0 || slice.h == 0 {
        return Err(meta_err(&format!("slice inválido: {}", slice.name)));
    }
    if slice.x.checked_add(slice.w).is_none_or(|v| v > width)
        || slice.y.checked_add(slice.h).is_none_or(|v| v > height)
    {
        return Err(meta_err(&format!(
            "slice '{}' fora do sprite ({}x{})",
            slice.name, width, height
        )));
    }
    let [left, right, top, bottom] = slice.margin;
    if left.saturating_add(right) > slice.w || top.saturating_add(bottom) > slice.h {
        return Err(meta_err(&format!(
            "margens do slice '{}' ultrapassam a região {}x{}",
            slice.name, slice.w, slice.h
        )));
    }
    Ok(())
}

/// Nome seguro para arquivo/TOML (`lower_snake_case` com `-`).
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

fn unique_names<'a>(names: impl Iterator<Item = &'a str>, what: &str) -> Result<(), EngineError> {
    let mut seen = std::collections::BTreeSet::new();
    for name in names {
        if name.is_empty() {
            return Err(meta_err(&format!("{what} sem nome")));
        }
        if !seen.insert(name) {
            return Err(meta_err(&format!("{what} duplicada: {name}")));
        }
    }
    Ok(())
}
