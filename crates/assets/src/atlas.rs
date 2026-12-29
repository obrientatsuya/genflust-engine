//! Deterministic indexed-sprite atlas packing for `.pak` builds (ENG-10-01-
//! S03): sorted shelf packing, binary `GATL` v1 format (width, height, raw
//! indexed pixels), bounds-checked decode. Pixel sources remain PNG+TOML.
use api::EngineError;

pub const MAX_ATLAS_DIM: u32 = 8192;
pub const MAX_ATLAS_PIXELS: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasRect {
    pub name: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atlas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub rects: Vec<AtlasRect>,
}

fn err(msg: impl AsRef<str>) -> EngineError {
    EngineError::new(
        "E178",
        format!("atlas inválido: {}", msg.as_ref()),
        "reconstrua o pak com engine build (fontes PNG/TOML continuam válidas)",
    )
}

/// Packs sprites into a deterministic shelf atlas: sorted by name, shelves
/// keyed by the tallest sprite of each row. Empty input yields a 1x1 atlas.
pub fn build(items: &[(String, u32, u32, Vec<u8>)]) -> Result<Atlas, EngineError> {
    if items.is_empty() {
        return Ok(Atlas {
            width: 1,
            height: 1,
            pixels: vec![api::TRANSPARENT],
            rects: Vec::new(),
        });
    }
    let mut sorted: Vec<&(String, u32, u32, Vec<u8>)> = items.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let max_w = sorted.iter().map(|s| s.1).max().unwrap_or(1);
    let total: u64 = sorted.iter().map(|s| u64::from(s.1) * u64::from(s.2)).sum();
    let area_w = (total as f64).sqrt().ceil() as u32;
    let width = max_w.max(area_w).clamp(1, MAX_ATLAS_DIM);
    let mut rects = Vec::with_capacity(sorted.len());
    let mut x = 0u32;
    let mut y = 0u32;
    let mut shelf_h = 0u32;
    for (name, w, h, pixels) in &sorted {
        if *w == 0 || *h == 0 || *w > MAX_ATLAS_DIM || *h > MAX_ATLAS_DIM {
            return Err(err(format!("dimensões inválidas para '{name}'")));
        }
        if pixels.len() != (*w as usize) * (*h as usize) {
            return Err(err(format!("pixels não batem com dimensões de '{name}'")));
        }
        if x + *w > width {
            x = 0;
            y = y
                .checked_add(shelf_h)
                .ok_or_else(|| err("altura estourou"))?;
            shelf_h = 0;
        }
        rects.push(AtlasRect {
            name: name.clone(),
            x,
            y,
            width: *w,
            height: *h,
        });
        x += *w;
        shelf_h = shelf_h.max(*h);
    }
    let height = y + shelf_h;
    if width > MAX_ATLAS_DIM || height > MAX_ATLAS_DIM {
        return Err(err(format!(
            "atlas {width}x{height} excede {MAX_ATLAS_DIM}"
        )));
    }
    let len = (width as usize) * (height as usize);
    if len > MAX_ATLAS_PIXELS {
        return Err(err("atlas excede limite de pixels"));
    }
    let mut pixels = vec![api::TRANSPARENT; len];
    for (item, rect) in sorted.iter().zip(rects.iter()) {
        for row in 0..rect.height {
            let src = (row * rect.width) as usize;
            let dst = ((rect.y + row) * width + rect.x) as usize;
            let count = rect.width as usize;
            pixels[dst..dst + count].copy_from_slice(&item.3[src..src + count]);
        }
    }
    Ok(Atlas {
        width,
        height,
        pixels,
        rects,
    })
}

/// Binary atlas payload: `GATL` + version u16 + width/height u32 + pixels.
pub fn encode(atlas: &Atlas) -> Vec<u8> {
    let mut out = Vec::with_capacity(14 + atlas.pixels.len());
    out.extend_from_slice(b"GATL");
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&atlas.width.to_le_bytes());
    out.extend_from_slice(&atlas.height.to_le_bytes());
    out.extend_from_slice(&atlas.pixels);
    out
}

/// Pixel payload of a `GATL` entry (rects live in the asset index).
pub fn decode_pixels(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), EngineError> {
    if bytes.len() < 14 || &bytes[..4] != b"GATL" {
        return Err(err("magic ausente"));
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != 1 {
        return Err(err(format!("versão {version}")));
    }
    let width = u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]);
    let height = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]);
    if width == 0 || height == 0 || width > MAX_ATLAS_DIM || height > MAX_ATLAS_DIM {
        return Err(err("dimensões fora do limite"));
    }
    let len = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| err("overflow de dimensões"))?;
    if len > MAX_ATLAS_PIXELS || bytes.len() != 14 + len {
        return Err(err("tamanho de pixels divergente"));
    }
    Ok((width, height, bytes[14..].to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_is_order_independent_and_pixel_exact() {
        let a = ("a".to_string(), 4, 2, (0..8u8).collect::<Vec<u8>>());
        let b = ("b".to_string(), 3, 3, (10..19u8).collect::<Vec<u8>>());
        let first = build(&[a.clone(), b.clone()]).unwrap();
        let second = build(&[b, a]).unwrap();
        assert_eq!(first, second);
        let (w, h, pixels) = decode_pixels(&encode(&first)).unwrap();
        assert_eq!((w, h), (first.width, first.height));
        assert_eq!(pixels, first.pixels);
        for rect in &first.rects {
            let src = if rect.name == "a" { 0u8 } else { 10 };
            let at = (rect.y * w + rect.x) as usize;
            assert_eq!(pixels[at], src);
        }
    }

    #[test]
    fn decode_rejects_corrupt_atlas() {
        let atlas = build(&[("s".into(), 2, 2, vec![1; 4])]).unwrap();
        let mut bytes = encode(&atlas);
        bytes.pop();
        assert_eq!(decode_pixels(&bytes).unwrap_err().code, "E178");
        assert_eq!(decode_pixels(b"nope").unwrap_err().code, "E178");
    }
}
