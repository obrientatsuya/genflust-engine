//! Minimal PSD reader: 8-bit RGB/RGBA/Grayscale, raw or PackBits RLE merged
//! image data (the composite PSD stores for compatibility). Layers are not
//! imported separately; the merged composite is converted to palette indices.
use api::EngineError;

use crate::import::RawImage;

const MAX_PIXELS: usize = 16_000_000;

fn psd_err(msg: impl Into<String>) -> EngineError {
    EngineError::new(
        "E170",
        msg,
        "export the PSD as 8-bit RGB/RGBA or PNG and import again",
    )
}

fn be16(data: &[u8], pos: usize) -> Result<u16, EngineError> {
    let bytes = data
        .get(pos..pos + 2)
        .ok_or_else(|| psd_err("PSD truncated while reading u16"))?;
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn be32(data: &[u8], pos: usize) -> Result<u32, EngineError> {
    let bytes = data
        .get(pos..pos + 4)
        .ok_or_else(|| psd_err("PSD truncated while reading u32"))?;
    Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn skip_section(data: &[u8], pos: &mut usize) -> Result<(), EngineError> {
    let len = be32(data, *pos)? as usize;
    *pos += 4;
    let end = pos
        .checked_add(len)
        .ok_or_else(|| psd_err("PSD section length overflow"))?;
    if end > data.len() {
        return Err(psd_err("PSD section extends past end of file"));
    }
    *pos = end;
    Ok(())
}

pub(crate) fn parse_psd(data: &[u8]) -> Result<RawImage, EngineError> {
    if data.len() < 26 || &data[0..4] != b"8BPS" {
        return Err(psd_err("not a PSD file (missing 8BPS header)"));
    }
    let version = be16(data, 4)?;
    if version != 1 {
        return Err(psd_err(format!("unsupported PSD version {version}")));
    }
    let channels = be16(data, 12)? as usize;
    let height = be32(data, 14)?;
    let width = be32(data, 18)?;
    let depth = be16(data, 22)?;
    let mode = be16(data, 24)?;
    if depth != 8 {
        return Err(psd_err(format!(
            "unsupported PSD depth {depth} (use 8-bit)"
        )));
    }
    if mode != 1 && mode != 3 {
        return Err(psd_err(format!(
            "unsupported PSD color mode {mode} (use RGB or Grayscale)"
        )));
    }
    let required = if mode == 1 { 1 } else { 3 };
    if channels < required || channels > 8 {
        return Err(psd_err(format!(
            "PSD has {channels} channel(s); expected {required}..8"
        )));
    }
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| psd_err("PSD dimensions overflow"))?;
    if pixels == 0 || pixels > MAX_PIXELS || width == 0 || height == 0 {
        return Err(psd_err(format!(
            "PSD dimensions {width}x{height} outside editor limit"
        )));
    }
    let mut pos = 26usize;
    skip_section(data, &mut pos)?; // color mode data
    skip_section(data, &mut pos)?; // image resources
    skip_section(data, &mut pos)?; // layer and mask info
    let compression = be16(data, pos)?;
    pos += 2;
    let planes = if mode == 1 { 1 } else { channels.min(4) };
    let total = pixels * planes;
    let mut raw = vec![0u8; total];
    match compression {
        0 => {
            let bytes = data
                .get(pos..pos + total)
                .ok_or_else(|| psd_err("PSD raw image data truncated"))?;
            raw.copy_from_slice(bytes);
        }
        1 => {
            let row_count = planes * height as usize;
            let counts_len = row_count * 2;
            let counts = data
                .get(pos..pos + counts_len)
                .ok_or_else(|| psd_err("PSD RLE row table truncated"))?;
            pos += counts_len;
            let w = width as usize;
            let h = height as usize;
            for ch in 0..planes {
                for y in 0..h {
                    let row_index = ch * h + y;
                    let byte_count =
                        u16::from_be_bytes([counts[row_index * 2], counts[row_index * 2 + 1]])
                            as usize;
                    let row = data
                        .get(pos..pos + byte_count)
                        .ok_or_else(|| psd_err("PSD RLE row data truncated"))?;
                    pos += byte_count;
                    let out_start = (ch * h + y) * w;
                    decode_packbits(row, &mut raw[out_start..out_start + w])?;
                }
            }
        }
        other => {
            return Err(psd_err(format!(
                "unsupported PSD compression {other} (use raw or RLE)"
            )));
        }
    }
    let mut rgba = Vec::with_capacity(pixels * 4);
    for i in 0..pixels {
        if mode == 1 {
            let g = raw[i];
            let a = if planes >= 2 { raw[pixels + i] } else { 255 };
            rgba.extend_from_slice(&[g, g, g, a]);
        } else {
            let r = raw[i];
            let g = raw[pixels + i];
            let b = raw[2 * pixels + i];
            let a = if planes >= 4 {
                raw[3 * pixels + i]
            } else {
                255
            };
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    Ok(RawImage {
        width,
        height,
        rgba,
    })
}

fn decode_packbits(row: &[u8], out: &mut [u8]) -> Result<(), EngineError> {
    let mut i = 0usize;
    let mut o = 0usize;
    while o < out.len() {
        let control = *row
            .get(i)
            .ok_or_else(|| psd_err("PSD PackBits row ended early"))? as i8;
        i += 1;
        match control {
            0..=127 => {
                let count = control as usize + 1;
                let bytes = row
                    .get(i..i + count)
                    .ok_or_else(|| psd_err("PSD PackBits literal truncated"))?;
                let take = count.min(out.len() - o);
                out[o..o + take].copy_from_slice(&bytes[..take]);
                o += take;
                i += count;
            }
            -127..=-1 => {
                let repeat = (1 - control as i32) as usize;
                let value = *row
                    .get(i)
                    .ok_or_else(|| psd_err("PSD PackBits repeat truncated"))?;
                i += 1;
                let take = repeat.min(out.len() - o);
                out[o..o + take].fill(value);
                o += take;
            }
            -128 => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(w: u32, h: u32, channels: u16, mode: u16) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(b"8BPS");
        d.extend_from_slice(&1u16.to_be_bytes());
        d.extend_from_slice(&[0u8; 6]);
        d.extend_from_slice(&channels.to_be_bytes());
        d.extend_from_slice(&h.to_be_bytes());
        d.extend_from_slice(&w.to_be_bytes());
        d.extend_from_slice(&8u16.to_be_bytes());
        d.extend_from_slice(&mode.to_be_bytes());
        d.extend_from_slice(&0u32.to_be_bytes());
        d.extend_from_slice(&0u32.to_be_bytes());
        d.extend_from_slice(&0u32.to_be_bytes());
        d
    }

    #[test]
    fn parses_raw_rgb_and_rgba() {
        let mut d = header(2, 1, 3, 3);
        d.extend_from_slice(&0u16.to_be_bytes());
        d.extend_from_slice(&[10, 20, 30, 40, 50, 60]);
        let img = parse_psd(&d).unwrap();
        assert_eq!((img.width, img.height), (2, 1));
        // Planar R/G/B planes: R=[10,20], G=[30,40], B=[50,60].
        assert_eq!(&img.rgba[..4], &[10, 30, 50, 255]);
        assert_eq!(&img.rgba[4..], &[20, 40, 60, 255]);

        let mut rgba = header(1, 1, 4, 3);
        rgba.extend_from_slice(&0u16.to_be_bytes());
        rgba.extend_from_slice(&[1, 2, 3, 4]);
        assert_eq!(&parse_psd(&rgba).unwrap().rgba, &[1, 2, 3, 4]);
    }

    #[test]
    fn parses_rle_packbits_and_rejects_bad_input() {
        // 2x2 grayscale, one channel: row 0 repeats 5 twice; row 1 literal 7,8.
        let mut d = header(2, 2, 1, 1);
        d.extend_from_slice(&1u16.to_be_bytes());
        let a = [0xFFu8, 5]; // -1 => repeat 2
        let b = [1u8, 7, 8]; // literal 2
        d.extend_from_slice(&(a.len() as u16).to_be_bytes());
        d.extend_from_slice(&(b.len() as u16).to_be_bytes());
        d.extend_from_slice(&a);
        d.extend_from_slice(&b);
        let img = parse_psd(&d).unwrap();
        assert_eq!(
            img.rgba,
            vec![5, 5, 5, 255, 5, 5, 5, 255, 7, 7, 7, 255, 8, 8, 8, 255]
        );
        assert_eq!(parse_psd(b"notpsd").unwrap_err().code, "E170");
    }
}
