//! PNG decoder for editor import (RGBA/RGB/Grayscale 8-bit).
use super::import::{RawImage, import_err};
use api::EngineError;

pub(super) fn decode_png(bytes: &[u8]) -> Result<RawImage, EngineError> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder
        .read_info()
        .map_err(|e| import_err(format!("invalid PNG: {e}")))?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| import_err("PNG output buffer too large"))?;
    let mut buf = vec![0u8; size];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| import_err(format!("could not decode PNG: {e}")))?;
    let data = &buf[..info.buffer_size()];
    let pixels = (info.width as usize * info.height as usize).max(1);
    if pixels > 16_000_000 {
        return Err(import_err("PNG dimensions exceed editor limit"));
    }
    let mut rgba = Vec::with_capacity(pixels * 4);
    match info.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(data),
        png::ColorType::Rgb => {
            for px in data.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in data {
                rgba.extend_from_slice(&[g, g, g, 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for px in data.as_chunks::<2>().0 {
                rgba.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
            }
        }
        other => {
            return Err(import_err(format!("unsupported PNG color type {other:?}")));
        }
    }
    Ok(RawImage {
        width: info.width,
        height: info.height,
        rgba,
    })
}
