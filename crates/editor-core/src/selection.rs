//! Seleção retangular e clipboard (ENG-07-05): máscara pura, sem alterar o
//! documento até uma ação explícita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Selection {
    /// Normaliza dois cantos (arraste invertido) e recorta ao sprite.
    pub fn from_drag(x0: i32, y0: i32, x1: i32, y1: i32, width: u32, height: u32) -> Self {
        let lx = x0.min(x1).clamp(0, width.saturating_sub(1) as i32) as u32;
        let ly = y0.min(y1).clamp(0, height.saturating_sub(1) as i32) as u32;
        let rx = x0.max(x1).clamp(0, width.saturating_sub(1) as i32) as u32;
        let by = y0.max(y1).clamp(0, height.saturating_sub(1) as i32) as u32;
        Self {
            x: lx,
            y: ly,
            w: rx - lx + 1,
            h: by - ly + 1,
        }
    }

    pub fn contains(&self, x: u32, y: u32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }

    pub fn is_empty(&self) -> bool {
        self.w == 0 || self.h == 0
    }

    pub fn translate(&self, dx: i32, dy: i32) -> Self {
        Self {
            x: (self.x as i32 + dx).max(0) as u32,
            y: (self.y as i32 + dy).max(0) as u32,
            w: self.w,
            h: self.h,
        }
    }
}

/// Região copiada de um frame para colar em frame compatível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clipboard {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub palette_hash: u64,
}

impl Clipboard {
    pub fn palette_hash(palette: &gfx::Palette) -> u64 {
        let mut bytes = Vec::with_capacity(palette.colors.len() * 3);
        for color in &palette.colors {
            bytes.extend_from_slice(&[color.r, color.g, color.b]);
        }
        assets::fnv1a(&bytes)
    }
}
