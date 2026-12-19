//! Raster/palette optimization measurements (ENG-06-17): correctness against
//! a naive reference plus ignored benchmarks for before/after evidence.
use std::time::Instant;

use api::Command;
use gfx::{Framebuffer, IndexedSprite, Palette, Raster};

fn subject(commands: &[Command], sprites: &[IndexedSprite], fb: &mut Framebuffer) {
    Raster::new().exec(commands, sprites, fb);
}

fn run_bench(iterations: u32) -> (u128, u128) {
    let opaque = IndexedSprite {
        width: 16,
        height: 16,
        pixels: vec![7u8; 256],
    };
    let mut mixed = vec![api::TRANSPARENT; 256];
    for (i, p) in mixed.iter_mut().enumerate() {
        if i % 3 != 0 {
            *p = 5;
        }
    }
    let mixed = IndexedSprite {
        width: 16,
        height: 16,
        pixels: mixed,
    };
    let sprites = [opaque.clone(), mixed];
    let commands = [
        Command::Clear { color: 0 },
        Command::Spr {
            index: 0,
            x: 40,
            y: 20,
            flipx: false,
            flipy: false,
            label: None,
        },
        Command::Spr {
            index: 1,
            x: -4,
            y: 8,
            flipx: true,
            flipy: false,
            label: None,
        },
    ];
    let mut fb = Framebuffer::with_size(320, 180);
    let start = Instant::now();
    for _ in 0..iterations {
        subject(&commands, &sprites, &mut fb);
    }
    let optimized = start.elapsed().as_nanos();
    let start = Instant::now();
    for _ in 0..iterations {
        // Naive reference without row-copy/clip precomputation.
        let mut naive = Framebuffer::with_size(320, 180);
        naive.clear(0);
        for sprite in &sprites {
            for py in 0..sprite.height as i32 {
                for px in 0..sprite.width as i32 {
                    let c = sprite.pixels[(py as u32 * sprite.width + px as u32) as usize];
                    if c != api::TRANSPARENT {
                        naive.set(41 + px, 21 + py, c);
                    }
                }
            }
        }
    }
    let naive = start.elapsed().as_nanos();
    (optimized, naive)
}

#[test]
fn optimization_is_pixel_identical_to_reference() {
    let opaque = IndexedSprite {
        width: 8,
        height: 8,
        pixels: vec![4u8; 64],
    };
    let mut t = vec![api::TRANSPARENT; 16];
    t[3] = 9;
    let transp = IndexedSprite {
        width: 4,
        height: 4,
        pixels: t,
    };
    let sprites = [opaque, transp];
    let commands = [
        Command::Clear { color: 1 },
        Command::Spr {
            index: 0,
            x: -3,
            y: -3,
            flipx: false,
            flipy: false,
            label: None,
        },
        Command::Spr {
            index: 1,
            x: 2,
            y: 2,
            flipx: false,
            flipy: false,
            label: None,
        },
    ];
    let mut optimized = Framebuffer::with_size(10, 10);
    subject(&commands, &sprites, &mut optimized);
    let mut reference = Framebuffer::with_size(10, 10);
    reference.clear(1);
    for (x, y) in [(0..5, 0..5), (2..6, 2..6)] {
        let sprite = if x.start == 0 {
            &sprites[0]
        } else {
            &sprites[1]
        };
        for py in y.start..y.end {
            for px in x.start..x.end {
                let sx = px - if x.start == 0 { -3 } else { 2 };
                let sy = py - if y.start == 0 { -3 } else { 2 };
                let c = sprite.pixels[(sy as u32 * sprite.width + sx as u32) as usize];
                if c != api::TRANSPARENT {
                    reference.set(px, py, c);
                }
            }
        }
    }
    assert_eq!(optimized.pixels(), reference.pixels());
}

#[test]
#[ignore]
fn bench_raster_and_palette_conversion() {
    let (optimized, naive) = run_bench(20_000);
    println!(
        "raster optimized_ms={:.2} naive_ms={:.2}",
        optimized as f64 / 1e6,
        naive as f64 / 1e6
    );
    let palette = Palette::default();
    let pixels = vec![3u8; 320 * 180];
    let start = Instant::now();
    for _ in 0..200 {
        let _ = gfx::indexed_rgba_bytes(&pixels, &palette);
    }
    let lut = start.elapsed().as_nanos();
    let start = Instant::now();
    for _ in 0..200 {
        let mut rgba = Vec::with_capacity(pixels.len() * 4);
        for &p in &pixels {
            let c = palette.rgba(p);
            rgba.extend_from_slice(&[c.r, c.g, c.b, 255]);
        }
    }
    let direct = start.elapsed().as_nanos();
    println!(
        "palette lut_encode_ms={:.2} direct_rgba_ms={:.2}",
        lut as f64 / 1e6,
        direct as f64 / 1e6
    );
}
