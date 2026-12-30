//! Decodificação PNG → sprite indexado pela paleta (alpha < 128 = transparente).
use std::path::Path;

use api::{EngineError, TRANSPARENT};
use gfx::{IndexedSprite, Palette};
/// PNG RGB/RGBA → sprite indexado pela paleta. Alpha < 128 vira `TRANSPARENT`.
pub fn load_png(path: &Path, palette: &Palette) -> Result<IndexedSprite, EngineError> {
    load_png_inner(path, palette).map_err(|e| e.at(path.display().to_string(), 0))
}

fn load_png_inner(path: &Path, palette: &Palette) -> Result<IndexedSprite, EngineError> {
    let file = std::fs::File::open(path).map_err(|e| {
        EngineError::new(
            "E100",
            format!("não consegui abrir {}: {e}", path.display()),
            "verifique o caminho e as permissões do arquivo",
        )
    })?;
    let file = std::io::BufReader::new(file);
    let decoder = png::Decoder::new(file);
    let mut reader = decoder.read_info().map_err(|e| {
        EngineError::new(
            "E100",
            format!("PNG corrompido {}: {e}", path.display()),
            "re-exporte o arquivo como PNG válido",
        )
    })?;
    // 16-bit nao e expandido para 8 bits: ler como 8 daria pixel garbled
    // silencioso; o header ja diz a profundidade, entao rejeita com E100.
    let header = (reader.info().bit_depth, reader.info().color_type);
    if header.0 != png::BitDepth::Eight {
        return Err(EngineError::new(
            "E100",
            format!(
                "{}: profundidade {:?} não suportada",
                path.display(),
                header.0
            ),
            "use PNG 8-bit RGB ou RGBA",
        ));
    }
    let bpp = match header.1 {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        other => {
            return Err(EngineError::new(
                "E100",
                format!("{}: formato {other:?} não suportado", path.display()),
                "use PNG 8-bit RGB ou RGBA",
            ));
        }
    };
    let mut buf = vec![0; reader.output_buffer_size().unwrap_or(1 << 26)];
    let info = reader.next_frame(&mut buf).map_err(|e| {
        EngineError::new(
            "E100",
            format!("PNG ilegível {}: {e}", path.display()),
            "re-exporte o arquivo como PNG válido",
        )
    })?;
    let raw = &buf[..info.buffer_size()];
    let (w, h) = (info.width, info.height);
    let mut pixels = Vec::with_capacity((w * h) as usize);
    for i in 0..(w * h) as usize {
        let o = i * bpp;
        if bpp == 4 && raw[o + 3] < 128 {
            pixels.push(TRANSPARENT);
            continue;
        }
        let c = gfx::Rgba {
            r: raw[o],
            g: raw[o + 1],
            b: raw[o + 2],
            a: 255,
        };
        pixels.push(palette.nearest(c));
    }
    Ok(IndexedSprite {
        width: w,
        height: h,
        pixels,
    })
}
