//! Raster inteiro determinístico e simetria (ENG-07-03/04): linha contínua,
//! retângulo, elipse, flood limitado e espelhamento com deduplicação.
use api::EngineError;

use crate::selection::Selection;

pub use api::TRANSPARENT;

/// Bresenham inteiro inclusivo nos dois sentidos (arraste invertido).
pub fn line_points(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let mut points = Vec::new();
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let (mut x, mut y) = (x0, y0);
    loop {
        points.push((x, y));
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    points
}

/// Retângulo delimitado por dois cantos (normaliza arraste invertido).
pub fn rect_points(x0: i32, y0: i32, x1: i32, y1: i32, filled: bool) -> Vec<(i32, i32)> {
    let (lx, rx) = (x0.min(x1), x0.max(x1));
    let (ty, by) = (y0.min(y1), y0.max(y1));
    let mut points = Vec::new();
    for y in ty..=by {
        for x in lx..=rx {
            let edge = x == lx || x == rx || y == ty || y == by;
            if filled || edge {
                points.push((x, y));
            }
        }
    }
    points
}

/// Elipse inscrita na caixa dos dois cantos; 1px, arraste invertido e
/// degenerados (largura/altura 1) têm resultado definido.
pub fn ellipse_points(x0: i32, y0: i32, x1: i32, y1: i32, filled: bool) -> Vec<(i32, i32)> {
    let (lx, rx) = (x0.min(x1), x0.max(x1));
    let (ty, by) = (y0.min(y1), y0.max(y1));
    let (cx2, cy2) = (i64::from(lx + rx), i64::from(ty + by));
    let (rx2, ry2) = (i64::from(rx - lx), i64::from(by - ty));
    if rx2 == 0 || ry2 == 0 {
        return rect_points(lx, ty, rx, by, true);
    }
    let inside = |x: i32, y: i32| -> bool {
        let dx = 2 * i64::from(x) - cx2;
        let dy = 2 * i64::from(y) - cy2;
        dx * dx * ry2 * ry2 + dy * dy * rx2 * rx2 <= rx2 * rx2 * ry2 * ry2
    };
    let mut points = Vec::new();
    for y in ty..=by {
        for x in lx..=rx {
            if !inside(x, y) {
                continue;
            }
            if filled
                || !(inside(x - 1, y) && inside(x + 1, y) && inside(x, y - 1) && inside(x, y + 1))
            {
                points.push((x, y));
            }
        }
    }
    points
}

/// Preenchimento conectado 4-vizinhos com pilha explícita e limite de pixels.
/// `clip` restringe a região à seleção (borda da seleção é limite).
pub fn flood_fill(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    start: (u32, u32),
    replacement: u8,
    clip: Option<Selection>,
) -> Result<Vec<usize>, EngineError> {
    let w = width as usize;
    let h = height as usize;
    if w == 0 || h == 0 || pixels.len() != w * h {
        return Err(EngineError::new(
            "E152",
            "buffer de pixels inconsistente para preenchimento",
            "garanta width*height == pixels.len()",
        ));
    }
    if w.saturating_mul(h) > 16_000_000 {
        return Err(EngineError::new(
            "E152",
            "imagem grande demais para balde de preenchimento",
            "reduza o sprite (limite do editor: 16M pixels)",
        ));
    }
    if start.0 >= width || start.1 >= height {
        return Ok(Vec::new());
    }
    if let Some(sel) = clip
        && !sel.contains(start.0, start.1)
    {
        return Ok(Vec::new());
    }
    let start_i = start.1 as usize * w + start.0 as usize;
    let target = pixels[start_i];
    if target == replacement {
        return Ok(Vec::new());
    }
    let mut changed = Vec::new();
    let mut stack = vec![start_i as u32];
    while let Some(raw) = stack.pop() {
        let idx = raw as usize;
        if pixels[idx] != target {
            continue;
        }
        let x = (idx % w) as u32;
        let y = (idx / w) as u32;
        if let Some(sel) = clip
            && !sel.contains(x, y)
        {
            continue;
        }
        pixels[idx] = replacement;
        changed.push(idx);
        if x > 0 {
            stack.push((idx - 1) as u32);
        }
        if (x as usize + 1) < w {
            stack.push((idx + 1) as u32);
        }
        if y > 0 {
            stack.push((idx - w) as u32);
        }
        if (y as usize + 1) < h {
            stack.push((idx + w) as u32);
        }
    }
    changed.sort_unstable();
    Ok(changed)
}

/// Eixos de simetria em coordenadas de centro de pixel (ex.: 3.5).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Symmetry {
    pub axis_x: Option<f64>,
    pub axis_y: Option<f64>,
}

impl Symmetry {
    pub fn enabled(&self) -> bool {
        self.axis_x.is_some() || self.axis_y.is_some()
    }

    /// Pontos espelhados únicos (inclui o original), ordenados e sem duplicar
    /// pixels sobre o eixo.
    pub fn expand(&self, x: i32, y: i32, width: u32, height: u32) -> Vec<(u32, u32)> {
        let mut raw = Vec::with_capacity(4);
        raw.push((x, y));
        if let Some(axis) = self.axis_x {
            let mx = (2.0 * axis - f64::from(x)).round() as i32;
            raw.push((mx, y));
        }
        if let Some(axis) = self.axis_y {
            let my = (2.0 * axis - f64::from(y)).round() as i32;
            raw.push((x, my));
        }
        if let (Some(ax), Some(ay)) = (self.axis_x, self.axis_y) {
            let mx = (2.0 * ax - f64::from(x)).round() as i32;
            let my = (2.0 * ay - f64::from(y)).round() as i32;
            raw.push((mx, my));
        }
        let mut out: Vec<(u32, u32)> = raw
            .into_iter()
            .filter(|&(px, py)| px >= 0 && py >= 0 && px < width as i32 && py < height as i32)
            .map(|(px, py)| (px as u32, py as u32))
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}
