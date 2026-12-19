//! Saída do framebuffer: PNG (RGBA via LUT de paleta) e hash determinístico.
//!
//! O hash é o contrato de reprodução (R7): mesma seed → mesmos bytes de
//! framebuffer → mesmo hash, em qualquer SO.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use api::EngineError;

use crate::{Framebuffer, Palette};

/// FNV-1a 64 sobre os pixels do framebuffer (ordem fixa de varredura).
pub fn frame_hash(fb: &Framebuffer) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in fb.pixels() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Escreve o framebuffer como PNG 8-bit RGB (conversão de paleta só aqui,
/// na saída — ENGINE_VISION2 §3.6-D).
pub fn write_png(fb: &Framebuffer, palette: &Palette, path: &Path) -> Result<(), EngineError> {
    write_indexed_png(fb.width, fb.height, fb.pixels(), palette, path)
}

/// Escreve pixels indexados de qualquer tamanho (mosaico/filmstrip).
pub fn write_indexed_png(
    width: usize,
    height: usize,
    pixels: &[u8],
    palette: &Palette,
    path: &Path,
) -> Result<(), EngineError> {
    if width == 0 || height == 0 || pixels.len() != width * height {
        return Err(EngineError::new(
            "E103",
            format!(
                "framebuffer inválido: {}x{} com {} pixels",
                width,
                height,
                pixels.len()
            ),
            "garanta width*height == pixels.len()",
        ));
    }
    let mut rgba = Vec::with_capacity(pixels.len() * 3);
    let mut lut = [[0u8; 3]; 256];
    for (i, entry) in lut.iter_mut().enumerate() {
        let c = palette.rgba(i as u8);
        *entry = [c.r, c.g, c.b];
    }
    for &p in pixels {
        rgba.extend_from_slice(&lut[p as usize]);
    }
    let file = std::fs::File::create(path).map_err(|e| {
        EngineError::new(
            "E103",
            format!("não consegui criar {}: {e}", path.display()),
            "verifique permissões de escrita do diretório de saída",
        )
    })?;
    let mut enc = png::Encoder::new(file, width as u32, height as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| {
        EngineError::new(
            "E103",
            format!("erro de PNG: {e}"),
            "erro interno de encoder",
        )
    })?;
    writer.write_image_data(&rgba).map_err(|e| {
        EngineError::new(
            "E103",
            format!("erro de PNG: {e}"),
            "erro interno de encoder",
        )
    })?;
    Ok(())
}

/// Codifica pixels indexados em PNG 8-bit RGBA: índice `TRANSPARENT` vira
/// alpha 0; os demais usam a LUT da paleta (mesma conversão de `write_png`).
pub fn encode_indexed_rgba_png(
    width: usize,
    height: usize,
    pixels: &[u8],
    palette: &Palette,
) -> Result<Vec<u8>, EngineError> {
    if width == 0 || height == 0 || pixels.len() != width * height {
        return Err(EngineError::new(
            "E103",
            format!(
                "sprite inválido: {}x{} com {} pixels",
                width,
                height,
                pixels.len()
            ),
            "garanta width*height == pixels.len()",
        ));
    }
    let rgba = indexed_rgba_bytes(pixels, palette);
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, width as u32, height as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| {
            EngineError::new(
                "E103",
                format!("erro de PNG: {e}"),
                "erro interno de encoder",
            )
        })?;
        writer.write_image_data(&rgba).map_err(|e| {
            EngineError::new(
                "E103",
                format!("erro de PNG: {e}"),
                "erro interno de encoder",
            )
        })?;
    }
    Ok(out)
}

/// Converts indexed pixels to RGBA through a 256-entry palette LUT (ENG-06-17).
pub fn indexed_rgba_bytes(pixels: &[u8], palette: &Palette) -> Vec<u8> {
    let mut lut = [[0u8; 4]; 256];
    for (i, entry) in lut.iter_mut().enumerate() {
        if i == api::TRANSPARENT as usize {
            *entry = [0, 0, 0, 0];
        } else {
            let c = palette.rgba(i as u8);
            *entry = [c.r, c.g, c.b, 255];
        }
    }
    let mut rgba = Vec::with_capacity(pixels.len() * 4);
    for &p in pixels {
        rgba.extend_from_slice(&lut[p as usize]);
    }
    rgba
}

/// Escreve pixels indexados como PNG RGBA (transparência preservada).
pub fn write_indexed_rgba_png(
    width: usize,
    height: usize,
    pixels: &[u8],
    palette: &Palette,
    path: &Path,
) -> Result<(), EngineError> {
    let bytes = encode_indexed_rgba_png(width, height, pixels, palette)?;
    std::fs::write(path, bytes).map_err(|e| {
        EngineError::new(
            "E103",
            format!("não consegui criar {}: {e}", path.display()),
            "verifique permissões de escrita do diretório",
        )
    })
}

/// Lê um PNG de entrada como RGB8 (RGBA/alfa perde o canal alfa).
pub fn read_rgb(path: &Path) -> Result<(usize, usize, Vec<u8>), EngineError> {
    let file = File::open(path).map_err(|e| {
        EngineError::new(
            "E103",
            format!("não consegui abrir {}: {e}", path.display()),
            "confira o caminho do PNG",
        )
    })?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| {
        EngineError::new(
            "E103",
            format!("erro de PNG em {}: {e}", path.display()),
            "confira se o arquivo é um PNG válido",
        )
    })?;
    let size = reader.output_buffer_size().ok_or_else(|| {
        EngineError::new(
            "E103",
            format!("PNG sem buffer de saída em {}", path.display()),
            "confira se o arquivo é um PNG válido",
        )
    })?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| {
        EngineError::new(
            "E103",
            format!("erro de PNG em {}: {e}", path.display()),
            "confira se o arquivo é um PNG válido",
        )
    })?;
    let data = &buf[..info.buffer_size()];
    let rgb = match info.color_type {
        png::ColorType::Rgb => data.to_vec(),
        png::ColorType::Rgba => data
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g]).collect(),
        png::ColorType::GrayscaleAlpha => data
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0]])
            .collect(),
        other => {
            return Err(EngineError::new(
                "E103",
                format!("PNG não suportado em {}: {other:?}", path.display()),
                "use PNG RGB/RGBA/grayscale de 8 bits",
            ));
        }
    };
    Ok((info.width as usize, info.height as usize, rgb))
}

/// Escreve RGB8 de qualquer tamanho (diff de imagens).
pub fn write_rgb_png(
    width: usize,
    height: usize,
    rgb: &[u8],
    path: &Path,
) -> Result<(), EngineError> {
    if width == 0 || height == 0 || rgb.len() != width * height * 3 {
        return Err(EngineError::new(
            "E103",
            format!("RGB inválido: {}x{} com {} bytes", width, height, rgb.len()),
            "garanta width*height*3 == rgb.len()",
        ));
    }
    let file = File::create(path).map_err(|e| {
        EngineError::new(
            "E103",
            format!("não consegui criar {}: {e}", path.display()),
            "verifique permissões de escrita do diretório de saída",
        )
    })?;
    let mut enc = png::Encoder::new(file, width as u32, height as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| {
        EngineError::new(
            "E103",
            format!("erro de PNG: {e}"),
            "erro interno de encoder",
        )
    })?;
    writer.write_image_data(rgb).map_err(|e| {
        EngineError::new(
            "E103",
            format!("erro de PNG: {e}"),
            "erro interno de encoder",
        )
    })?;
    Ok(())
}
