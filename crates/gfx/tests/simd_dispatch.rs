//! Runtime SIMD variant reports itself and stays pixel-identical to a scalar
//! LUT reference; ignored benchmark captures local performance evidence.
use std::time::Instant;

use gfx::{Palette, indexed_rgba_bytes, simd_variant};

fn scalar_reference(pixels: &[u8], palette: &Palette) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() * 4);
    for &p in pixels {
        if p == api::TRANSPARENT {
            out.extend_from_slice(&[0, 0, 0, 0]);
        } else {
            let c = palette.rgba(p);
            out.extend_from_slice(&[c.r, c.g, c.b, 255]);
        }
    }
    out
}

#[test]
fn dispatch_matches_reference_and_reports_variant() {
    let variant = simd_variant();
    assert!(variant == "avx2" || variant == "baseline");
    #[cfg(target_arch = "x86_64")]
    {
        let expected = if std::arch::is_x86_feature_detected!("avx2") {
            "avx2"
        } else {
            "baseline"
        };
        assert_eq!(variant, expected);
    }
    let palette = Palette::default();
    let pixels: Vec<u8> = (0..=255u8).cycle().take(320 * 180).collect();
    assert_eq!(
        indexed_rgba_bytes(&pixels, &palette),
        scalar_reference(&pixels, &palette)
    );
}

fn scalar_lut(pixels: &[u8], palette: &Palette) -> Vec<u8> {
    let mut lut = [[0u8; 4]; 256];
    for (i, entry) in lut.iter_mut().enumerate() {
        if i == api::TRANSPARENT as usize {
            *entry = [0, 0, 0, 0];
        } else {
            let c = palette.rgba(i as u8);
            *entry = [c.r, c.g, c.b, 255];
        }
    }
    let mut out = Vec::with_capacity(pixels.len() * 4);
    for &p in pixels {
        out.extend_from_slice(&lut[p as usize]);
    }
    out
}

#[test]
#[ignore = "local performance evidence; run with --release --ignored --nocapture"]
fn bench_palette_lut_dispatch() {
    let palette = Palette::default();
    let pixels: Vec<u8> = (0..=255u8).cycle().take(320 * 180).collect();
    let iterations = 400u32;
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        let rgba = scalar_lut(&pixels, &palette);
        checksum ^= u64::from(rgba[7]) ^ rgba.len() as u64;
    }
    let scalar_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let mut digest = 0u64;
    for _ in 0..iterations {
        let rgba = indexed_rgba_bytes(&pixels, &palette);
        digest ^= u64::from(rgba[7]) ^ rgba.len() as u64;
    }
    let dispatch_ms = start.elapsed().as_secs_f64() * 1000.0;
    let equal = scalar_lut(&pixels, &palette) == indexed_rgba_bytes(&pixels, &palette);
    assert_eq!(checksum, digest);
    println!(
        "simd_palette_lut: variant={} frames={iterations} scalar_ms={scalar_ms:.2} dispatch_ms={dispatch_ms:.2} speedup={:.2}x hash_equal={equal} checksum={digest}",
        simd_variant(),
        scalar_ms / dispatch_ms.max(f64::EPSILON)
    );
}
