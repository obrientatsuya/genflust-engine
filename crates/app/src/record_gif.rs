//! Codificador GIF89a puro em Rust (ENG-08-08): paleta indexada 32 cores,
//! LZW determinístico e atraso por frame em centésimos; sem dependência
//! externa, licença própria do projeto.
use std::collections::HashMap;

use api::EngineError;
use gfx::Palette;

pub fn encode_gif(
    width: usize,
    height: usize,
    frames: &[Vec<u8>],
    palette: &Palette,
    delay_cs: u16,
) -> Result<Vec<u8>, EngineError> {
    if width == 0 || height == 0 || frames.is_empty() {
        return Err(gif_err("GIF has no frames or invalid dimensions"));
    }
    if width > 65535 || height > 65535 {
        return Err(gif_err("dimensions exceed the GIF limit (65535)"));
    }
    let expected = width * height;
    if frames.iter().any(|f| f.len() != expected) {
        return Err(gif_err("frame size does not match width*height"));
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"GIF89a");
    out.extend_from_slice(&(width as u16).to_le_bytes());
    out.extend_from_slice(&(height as u16).to_le_bytes());
    // GCT presente, 8 bits de resolução, tabela global com 32 cores (size=4).
    out.extend_from_slice(&[0xF4, 0x00, 0x00]);
    for i in 0..32usize {
        let c = palette.rgba(i as u8);
        out.extend_from_slice(&[c.r, c.g, c.b]);
    }
    // Loop infinito (NETSCAPE2.0).
    out.extend_from_slice(&[
        0x21, 0xFF, 0x0B, b'N', b'E', b'T', b'S', b'C', b'A', b'P', b'E', b'2', b'.', b'0', 0x03,
        0x01, 0x00, 0x00, 0x00,
    ]);
    let delay = delay_cs.max(1);
    for frame in frames {
        // Graphic Control Extension: disposal=1 (não descarta), sem transparência.
        out.extend_from_slice(&[0x21, 0xF9, 0x04, 0x04]);
        out.extend_from_slice(&delay.to_le_bytes());
        out.extend_from_slice(&[0x00, 0x00]);
        // Image Descriptor.
        out.push(0x2C);
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&(width as u16).to_le_bytes());
        out.extend_from_slice(&(height as u16).to_le_bytes());
        out.push(0x00);
        // Image data: LZW min code size 8 (índices 0..31).
        out.push(8);
        let compressed = lzw_encode(frame)?;
        for chunk in compressed.chunks(255) {
            out.push(chunk.len() as u8);
            out.extend_from_slice(chunk);
        }
        out.push(0x00);
    }
    out.push(0x3B);
    Ok(out)
}

fn lzw_encode(data: &[u8]) -> Result<Vec<u8>, EngineError> {
    const MIN_CODE_SIZE: u8 = 8;
    const CLEAR: u16 = 1 << 8;
    const END: u16 = CLEAR + 1;
    if data.is_empty() {
        return Err(gif_err("empty frame"));
    }
    let mut writer = BitWriter::default();
    let mut dict: HashMap<(u16, u8), u16> = HashMap::new();
    let mut code_size = MIN_CODE_SIZE + 1;
    let mut next_code = END + 1;
    writer.write(CLEAR, code_size);
    let mut current = u16::from(data[0]);
    for &byte in &data[1..] {
        let key = (current, byte);
        if let Some(&code) = dict.get(&key) {
            current = code;
            continue;
        }
        writer.write(current, code_size);
        if next_code < 4096 {
            dict.insert(key, next_code);
            next_code += 1;
            // O decoder so aceita o proximo codigo com o tamanho novo depois
            // que o codigo criado (next_code - 1) ja nao cabe em code_size
            // bits: next_code precisa PASSAR de 2^code_size. Com `==` o
            // encoder crescia um codigo antes e o stream ficava invalido.
            if next_code > (1u16 << code_size) && code_size < 12 {
                code_size += 1;
            }
        } else {
            writer.write(CLEAR, code_size);
            dict.clear();
            code_size = MIN_CODE_SIZE + 1;
            next_code = END + 1;
        }
        current = u16::from(byte);
    }
    writer.write(current, code_size);
    writer.write(END, code_size);
    Ok(writer.finish())
}

#[derive(Default)]
struct BitWriter {
    bytes: Vec<u8>,
    buffer: u32,
    bits: u8,
}

impl BitWriter {
    fn write(&mut self, code: u16, size: u8) {
        self.buffer |= u32::from(code) << self.bits;
        self.bits += size;
        while self.bits >= 8 {
            self.bytes.push((self.buffer & 0xFF) as u8);
            self.buffer >>= 8;
            self.bits -= 8;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            self.bytes.push((self.buffer & 0xFF) as u8);
        }
        self.bytes
    }
}

fn gif_err(msg: &str) -> EngineError {
    EngineError::new(
        "E162",
        format!("GIF encoding failed: {msg}"),
        "use non-empty frames and a .gif output with valid width*height",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx::Palette;

    /// Decodificador mínimo LZW do próprio teste para provar roundtrip.
    fn decode_first_frame(gif: &[u8]) -> (usize, usize, Vec<u8>) {
        assert_eq!(&gif[0..6], b"GIF89a");
        let w = u16::from_le_bytes([gif[6], gif[7]]) as usize;
        let h = u16::from_le_bytes([gif[8], gif[9]]) as usize;
        let packed = gif[10];
        assert_eq!(packed & 0x80, 0x80);
        let table_len = 3 * (1usize << ((packed & 0x07) + 1));
        let mut p = 13 + table_len;
        // Pula extensões até o separador de imagem 0x2C.
        while gif[p] != 0x2C {
            if gif[p] == 0x21 {
                p += 2;
                while gif[p] != 0 {
                    let n = gif[p] as usize;
                    p += 1 + n;
                }
                p += 1;
            } else {
                panic!("byte inesperado {}", gif[p]);
            }
        }
        p += 1;
        let iw = u16::from_le_bytes([gif[p + 4], gif[p + 5]]) as usize;
        let ih = u16::from_le_bytes([gif[p + 6], gif[p + 7]]) as usize;
        assert_eq!((iw, ih), (w, h));
        p += 9;
        let min_code = gif[p] as u16;
        p += 1;
        let mut data = Vec::new();
        while gif[p] != 0 {
            let n = gif[p] as usize;
            data.extend_from_slice(&gif[p + 1..p + 1 + n]);
            p += 1 + n;
        }
        let clear = 1u16 << min_code;
        let end = clear + 1;
        let mut dict: Vec<Vec<u8>> = vec![Vec::new(); 4096];
        for (i, slot) in dict.iter_mut().enumerate().take(256) {
            *slot = vec![i as u8];
        }
        let mut size = min_code + 1;
        let mut next = end + 1;
        let mut bit_pos = 0usize;
        let mut read = |size: u16| -> u16 {
            let mut code = 0u16;
            for i in 0..size {
                let byte = data[bit_pos / 8];
                let bit = (byte >> (bit_pos % 8)) & 1;
                code |= u16::from(bit) << i;
                bit_pos += 1;
            }
            code
        };
        let mut out = Vec::new();
        let mut prev: Option<Vec<u8>> = None;
        loop {
            let code = read(size);
            if code == clear {
                size = min_code + 1;
                next = end + 1;
                prev = None;
                continue;
            }
            if code == end {
                break;
            }
            let entry = if code < next {
                dict[code as usize].clone()
            } else {
                let mut p = prev.clone().expect("code without prefix");
                p.push(p[0]);
                p
            };
            out.extend_from_slice(&entry);
            if let Some(prev_vec) = prev
                && next < 4096
            {
                let mut add = prev_vec;
                add.push(entry[0]);
                dict[next as usize] = add;
                next += 1;
                if next == (1 << size) && size < 12 {
                    size += 1;
                }
            }
            prev = Some(entry);
        }
        (w, h, out)
    }

    #[test]
    fn gif_roundtrip_survives_lzw_code_size_growth_and_dictionary_reset() {
        // Frames grandes o bastante para o dicionario LZW passar de 512, 1024 e 2048
        // codigos e encher (4096): forca o crescimento do code size e o CLEAR.
        let palette = Palette::default();
        let (w, h) = (96usize, 96usize);
        let frame: Vec<u8> = (0..w * h)
            .map(|i| ((i * 7 + i / 13 + i / 97) % 32) as u8)
            .collect();
        let gif = encode_gif(w, h, std::slice::from_ref(&frame), &palette, 5).unwrap();
        let (dw, dh, pixels) = decode_first_frame(&gif);
        assert_eq!((dw, dh), (w, h));
        assert_eq!(pixels, frame);
    }

    #[test]
    fn gif_roundtrip_preserves_indices_and_delay() {
        let palette = Palette::default();
        let frames = vec![vec![1u8, 2, 3, 4], vec![4u8, 3, 2, 1]];
        let gif = encode_gif(2, 2, &frames, &palette, 5).unwrap();
        assert_eq!(&gif[gif.len() - 1..], &[0x3B]);
        let (w, h, pixels) = decode_first_frame(&gif);
        assert_eq!((w, h), (2, 2));
        assert_eq!(pixels, frames[0]);
        assert!(gif.windows(2).any(|w| w == [5, 0]), "delay 5cs no GCE");
    }
}
