//! Palette LUT expansion with runtime SIMD dispatch (ENG-10-04-S02):
//! baseline scalar on every target, AVX2 when the CPU and x86_64 target
//! support it. Both paths produce identical RGBA bytes (R7).
use crate::Palette;

/// Selected implementation name for diagnostics (`"avx2"` or `"baseline"`).
pub fn simd_variant() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            return "avx2";
        }
    }
    "baseline"
}

/// Converts indexed pixels to RGBA through the 256-entry palette LUT.
pub fn indexed_rgba_bytes(pixels: &[u8], palette: &Palette) -> Vec<u8> {
    let lut = build_lut(palette);
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: guarded by runtime AVX2 detection; buffer bounds checked
            // by `expand_avx2` and inputs are valid slices.
            return unsafe { expand_avx2(pixels, &lut) };
        }
    }
    expand_scalar(pixels, &lut)
}

fn build_lut(palette: &Palette) -> [u32; 256] {
    let mut lut = [0u32; 256];
    for (i, entry) in lut.iter_mut().enumerate() {
        if i == api::TRANSPARENT as usize {
            *entry = 0;
        } else {
            let c = palette.rgba(i as u8);
            *entry = u32::from_le_bytes([c.r, c.g, c.b, 255]);
        }
    }
    lut
}

fn expand_scalar(pixels: &[u8], lut: &[u32; 256]) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() * 4);
    for &p in pixels {
        out.extend_from_slice(&lut[p as usize].to_le_bytes());
    }
    out
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn expand_avx2(pixels: &[u8], lut: &[u32; 256]) -> Vec<u8> {
    use std::arch::x86_64::*;
    let mut out = vec![0u8; pixels.len() * 4];
    let mut i = 0usize;
    let lut_ptr = lut.as_ptr() as *const i32;
    // SAFETY: every load/store is bounded by chunk checks below.
    unsafe {
        while i + 8 <= pixels.len() {
            let bytes = _mm_loadl_epi64(pixels.as_ptr().add(i) as *const __m128i);
            let idx = _mm256_cvtepu8_epi32(bytes);
            let gathered = _mm256_i32gather_epi32(lut_ptr, idx, 4);
            _mm256_storeu_si256(out.as_mut_ptr().add(i * 4) as *mut __m256i, gathered);
            i += 8;
        }
    }
    for j in i..pixels.len() {
        let bytes = lut[pixels[j] as usize].to_le_bytes();
        out[j * 4..j * 4 + 4].copy_from_slice(&bytes);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_is_known_and_output_matches_scalar() {
        assert!(matches!(simd_variant(), "avx2" | "baseline"));
        let mut palette = Palette::default();
        for i in 0..40u16 {
            palette
                .colors
                .push(crate::Rgba::rgb(i as u8, (i * 3) as u8, 255 - i as u8));
        }
        let lut = build_lut(&palette);
        let pixels: Vec<u8> = (0..=255u8).cycle().take(1031).collect();
        let scalar = expand_scalar(&pixels, &lut);
        let dispatched = indexed_rgba_bytes(&pixels, &palette);
        assert_eq!(scalar, dispatched);
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: feature checked above.
            let avx = unsafe { expand_avx2(&pixels, &lut) };
            assert_eq!(avx, scalar);
        }
    }
}
