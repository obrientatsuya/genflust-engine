//! Palette indexed by `u8` (default 32 colors, expandable to 255). Index 255
//! is reserved for editor transparency, so palette indices are 0..=254.
use std::path::Path;

use api::EngineError;

/// Maximum palette entries (index 255 is the transparent sentinel).
pub const MAX_PALETTE_COLORS: usize = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
}

/// Default PICO-8 palette (32 colors).
pub const PALETTE_PICO8: [Rgba; 32] = [
    Rgba::rgb(0x00, 0x00, 0x00),
    Rgba::rgb(0x1D, 0x2B, 0x53),
    Rgba::rgb(0x7E, 0x25, 0x53),
    Rgba::rgb(0x00, 0x87, 0x51),
    Rgba::rgb(0xAB, 0x52, 0x36),
    Rgba::rgb(0x5F, 0x57, 0x4F),
    Rgba::rgb(0xC2, 0xC3, 0xC7),
    Rgba::rgb(0xFF, 0xF1, 0xE8),
    Rgba::rgb(0xFF, 0x00, 0x4D),
    Rgba::rgb(0xFF, 0xA3, 0x00),
    Rgba::rgb(0xFF, 0xEC, 0x27),
    Rgba::rgb(0x00, 0xE4, 0x36),
    Rgba::rgb(0x29, 0xAD, 0xFF),
    Rgba::rgb(0x83, 0x76, 0x9C),
    Rgba::rgb(0xFF, 0x77, 0xA8),
    Rgba::rgb(0xFF, 0xCC, 0xAA),
    Rgba::rgb(0x29, 0x18, 0x14),
    Rgba::rgb(0x11, 0x1D, 0x35),
    Rgba::rgb(0x42, 0x21, 0x36),
    Rgba::rgb(0x12, 0x53, 0x59),
    Rgba::rgb(0x74, 0x2F, 0x29),
    Rgba::rgb(0x49, 0x33, 0x3B),
    Rgba::rgb(0xA2, 0x88, 0x79),
    Rgba::rgb(0xF3, 0xEF, 0x7D),
    Rgba::rgb(0xBE, 0x12, 0x50),
    Rgba::rgb(0xFF, 0x6C, 0x24),
    Rgba::rgb(0xA8, 0xE7, 0x2E),
    Rgba::rgb(0x00, 0xB5, 0x43),
    Rgba::rgb(0x06, 0x5A, 0xB5),
    Rgba::rgb(0x75, 0x46, 0x65),
    Rgba::rgb(0xFF, 0x6E, 0x59),
    Rgba::rgb(0xFF, 0x9D, 0x81),
];

/// Project palette: starts with the 32 PICO-8 colors; a text file `i hex`
/// may override entries and append indices up to 254.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub colors: Vec<Rgba>,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            colors: PALETTE_PICO8.to_vec(),
        }
    }
}

impl Palette {
    /// Load `i rrggbb` lines; missing slots keep their PICO-8 default.
    pub fn load(path: &Path) -> Result<Self, EngineError> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            EngineError::new(
                "E101",
                format!("could not read palette {}: {e}", path.display()),
                "check engine.toml palette = ... path",
            )
        })?;
        let mut colors = PALETTE_PICO8.to_vec();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (idx, hex) = line.split_once(char::is_whitespace).ok_or_else(|| {
                EngineError::new(
                    "E102",
                    format!("palette line {}: expected `i hex`", n + 1),
                    "e.g. `7 fff1e8` (index 0..254, color rrggbb)",
                )
            })?;
            let idx: usize = idx.trim().parse().map_err(|_| {
                EngineError::new(
                    "E102",
                    format!("palette line {}: invalid index `{idx}`", n + 1),
                    "index must be 0..254 (255 is transparency)",
                )
            })?;
            if idx >= MAX_PALETTE_COLORS {
                return Err(EngineError::new(
                    "E102",
                    format!(
                        "palette line {}: index {idx} outside 0..{}",
                        n + 1,
                        MAX_PALETTE_COLORS - 1
                    ),
                    "index must be 0..254 (255 is transparency)",
                ));
            }
            let hex = hex.trim();
            if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(EngineError::new(
                    "E102",
                    format!("palette line {}: invalid color `{hex}`", n + 1),
                    "format rrggbb, e.g. `ff004d`",
                ));
            }
            let v = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0);
            if idx >= colors.len() {
                colors.resize_with(idx + 1, || PALETTE_PICO8[idx % PALETTE_PICO8.len()]);
            }
            colors[idx] = Rgba::rgb(v(0), v(2), v(4));
        }
        Ok(Self { colors })
    }

    pub fn len(&self) -> usize {
        self.colors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    pub fn rgba(&self, index: u8) -> Rgba {
        self.colors
            .get(index as usize)
            .or_else(|| self.colors.last())
            .copied()
            .unwrap_or(Rgba::rgb(0, 0, 0))
    }

    /// Binary palette for packaged runtime (`GPAL` v1 + count + RGBA entries).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(10 + self.colors.len() * 4);
        out.extend_from_slice(b"GPAL");
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&(self.colors.len() as u32).to_le_bytes());
        for c in &self.colors {
            out.extend_from_slice(&[c.r, c.g, c.b, c.a]);
        }
        out
    }

    /// Decodes a palette from `to_bytes`, rejecting bad magic/version/limits.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, EngineError> {
        let bad = |msg: &str| {
            EngineError::new(
                "E178",
                format!("paleta binária inválida: {msg}"),
                "reconstrua o pak com engine build",
            )
        };
        if bytes.len() < 10 || &bytes[..4] != b"GPAL" {
            return Err(bad("magic ausente"));
        }
        let version = u16::from_le_bytes([bytes[4], bytes[5]]);
        if version != 1 {
            return Err(bad(&format!("versão {version}")));
        }
        let count = u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]) as usize;
        if count == 0 || count > MAX_PALETTE_COLORS {
            return Err(bad("quantidade de cores fora de 1..255"));
        }
        if bytes.len() != 10 + count * 4 {
            return Err(bad("tamanho não bate com a contagem"));
        }
        let mut colors = Vec::with_capacity(count);
        for chunk in bytes[10..].as_chunks::<4>().0 {
            colors.push(Rgba {
                r: chunk[0],
                g: chunk[1],
                b: chunk[2],
                a: chunk[3],
            });
        }
        Ok(Self { colors })
    }

    /// Deterministic project content hash (FNV-1a over colors, hex 16).
    pub fn content_hash(&self) -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        for byte in self.to_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash
    }

    /// Exact palette index for a color, if present.
    pub fn exact_index(&self, c: Rgba) -> Option<u8> {
        self.colors
            .iter()
            .position(|p| p.r == c.r && p.g == c.g && p.b == c.b)
            .map(|i| i as u8)
    }

    /// Append a new color slot (or return the existing slot with that RGB).
    pub fn add_color(&mut self, color: Rgba) -> Result<u8, EngineError> {
        if let Some(index) = self.exact_index(color) {
            return Ok(index);
        }
        if self.colors.len() >= MAX_PALETTE_COLORS {
            return Err(EngineError::new(
                "E102",
                format!(
                    "palette full: {} colors (max {MAX_PALETTE_COLORS})",
                    self.colors.len()
                ),
                "reuse an existing color or reduce palette entries to 255",
            ));
        }
        self.colors.push(color);
        Ok((self.colors.len() - 1) as u8)
    }

    /// Nearest palette index for a source image color (Euclidean RGB).
    pub fn nearest(&self, c: Rgba) -> u8 {
        let mut best = 0u8;
        let mut best_d = i64::MAX;
        for (i, p) in self.colors.iter().enumerate() {
            let dr = p.r as i64 - c.r as i64;
            let dg = p.g as i64 - c.g as i64;
            let db = p.b as i64 - c.b as i64;
            let d = dr * dr + dg * dg + db * db;
            if d < best_d {
                best_d = d;
                best = i as u8;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "genflust-palette-{}-{name}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn loads_more_than_32_colors_and_rejects_255() {
        let dir = tmp("more");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("p.txt");
        let mut text = String::new();
        for i in 0..40 {
            text.push_str(&format!("{i} {:02x}{:02x}{:02x}\n", i, i + 1, i + 2));
        }
        std::fs::write(&path, &text).unwrap();
        let palette = Palette::load(&path).unwrap();
        assert_eq!(palette.len(), 40);
        assert_eq!(palette.colors[35], Rgba::rgb(35, 36, 37));
        assert_eq!(palette.rgba(39).b, 41);
        assert_eq!(palette.nearest(Rgba::rgb(35, 36, 37)), 35);
        std::fs::write(&path, "255 000000\n").unwrap();
        assert_eq!(Palette::load(&path).unwrap_err().code, "E102");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn add_color_extends_and_deduplicates() {
        let mut palette = Palette::default();
        let idx = palette.add_color(Rgba::rgb(1, 2, 3)).unwrap();
        assert_eq!(idx, 32);
        assert_eq!(palette.len(), 33);
        assert_eq!(palette.add_color(Rgba::rgb(1, 2, 3)).unwrap(), idx);
        while palette.len() < MAX_PALETTE_COLORS {
            palette.colors.push(Rgba::rgb(9, 9, 9));
        }
        assert!(palette.add_color(Rgba::rgb(7, 7, 7)).is_err());
    }
}
