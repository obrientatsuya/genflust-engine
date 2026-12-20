//! Phase 11 (ENG-11-01) isolated studies: an alternative RGBA renderer behind
//! `api::Renderer` (prototype only, not production code) and a reproducible
//! software-limit benchmark across supported resolutions.
use std::path::Path;
use std::time::Instant;

use api::{Command, EngineError, Renderer, Sprite};
use gfx::{Palette, SoftwareRenderer};

/// Test-only "GPU-like" renderer prototype: owns an RGBA8 target, expands
/// palette indices at draw time, hashes RGBA16 bytes and writes RGB PNG.
struct AltRgbaRenderer {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
    palette: Palette,
}

impl AltRgbaRenderer {
    fn new(palette: Palette) -> Self {
        Self::with_size(palette, api::WIDTH, api::HEIGHT)
    }

    fn with_size(palette: Palette, width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; width * height * 4],
            palette,
        }
    }

    fn put(&mut self, x: i32, y: i32, color: u8) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return;
        }
        let c = self.palette.rgba(color);
        let at = (y as usize * self.width + x as usize) * 4;
        self.rgba[at..at + 4].copy_from_slice(&[c.r, c.g, c.b, 255]);
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        let c = self.palette.rgba(color);
        let px = [c.r, c.g, c.b, 255];
        for yy in y.max(0)..(y + h).min(self.height as i32) {
            for xx in x.max(0)..(x + w).min(self.width as i32) {
                let at = (yy as usize * self.width + xx as usize) * 4;
                self.rgba[at..at + 4].copy_from_slice(&px);
            }
        }
    }
}

impl Renderer for AltRgbaRenderer {
    fn draw(&mut self, commands: &[Command], sprites: &[Sprite]) -> Result<(), EngineError> {
        let mut cam = (0i32, 0i32);
        for cmd in commands {
            match cmd {
                Command::Clear { color } => {
                    let c = self.palette.rgba(*color);
                    for px in self.rgba.as_chunks_mut::<4>().0 {
                        px.copy_from_slice(&[c.r, c.g, c.b, 255]);
                    }
                }
                Command::Cam { x, y } => cam = (*x, *y),
                Command::Rect { x, y, w, h, color } => {
                    self.fill(x - cam.0, y - cam.1, *w, *h, *color)
                }
                Command::RectB { x, y, w, h, color } => {
                    let (x, y) = (x - cam.0, y - cam.1);
                    self.fill(x, y, *w, 1, *color);
                    self.fill(x, y + h - 1, *w, 1, *color);
                    self.fill(x, y, 1, *h, *color);
                    self.fill(x + w - 1, y, 1, *h, *color);
                }
                Command::Spr {
                    index,
                    x,
                    y,
                    flipx,
                    flipy,
                    ..
                } => {
                    let Some(sprite) = sprites.get(*index as usize) else {
                        continue;
                    };
                    for py in 0..sprite.height as i32 {
                        for px in 0..sprite.width as i32 {
                            let sx = if *flipx {
                                sprite.width as i32 - 1 - px
                            } else {
                                px
                            };
                            let sy = if *flipy {
                                sprite.height as i32 - 1 - py
                            } else {
                                py
                            };
                            let c = sprite.pixels[(sy as u32 * sprite.width + sx as u32) as usize];
                            if c != api::TRANSPARENT {
                                self.put(x - cam.0 + px, y - cam.1 + py, c);
                            }
                        }
                    }
                }
                Command::Text { .. } => {}
            }
        }
        Ok(())
    }

    fn frame_hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        for b in &self.rgba {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    fn save_png(&self, out: &Path) -> Result<(), EngineError> {
        if let Some(parent) = out.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| {
                EngineError::new(
                    "E103",
                    format!("alt renderer could not create {}: {e}", parent.display()),
                    "use a writable path",
                )
            })?;
        }
        let rgb: Vec<u8> = self
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        gfx::write_rgb_png(self.width, self.height, &rgb, out)
    }
}

fn scene_commands() -> Vec<Command> {
    vec![
        Command::Clear { color: 1 },
        Command::Rect {
            x: 2,
            y: 2,
            w: 20,
            h: 10,
            color: 8,
        },
        Command::Spr {
            index: 0,
            x: 5,
            y: 4,
            flipx: false,
            flipy: false,
            label: None,
        },
    ]
}

#[test]
fn alternate_renderer_passes_contract_visual_parity_hash_differs() {
    contract_suite::renderer_contract(|| AltRgbaRenderer::new(Palette::default()));
    let sprites = [Sprite::solid(4, 4, 11)];
    let commands = scene_commands();
    let dir = std::env::temp_dir().join(format!("genflust-p11-renderer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let mut alt = AltRgbaRenderer::new(Palette::default());
    let mut soft = SoftwareRenderer::new(Palette::default());
    alt.draw(&commands, &sprites).unwrap();
    soft.draw(&commands, &sprites).unwrap();
    let alt_png = dir.join("alt.png");
    let soft_png = dir.join("soft.png");
    alt.save_png(&alt_png).unwrap();
    soft.save_png(&soft_png).unwrap();
    let (aw, ah, argb) = gfx::read_rgb(&alt_png).unwrap();
    let (sw, sh, srgb) = gfx::read_rgb(&soft_png).unwrap();
    assert_eq!((aw, ah), (sw, sh));
    assert_eq!(
        argb, srgb,
        "prototype is visually identical for supported subset"
    );
    assert_ne!(
        alt.frame_hash(),
        soft.frame_hash(),
        "RGBA hash differs from indexed framebuffer hash -> goldens are backend-specific"
    );
    assert_eq!(
        std::mem::size_of_val(&alt.rgba[0]) * alt.rgba.len(),
        soft.framebuffer().width * soft.framebuffer().height * 4
    );
    std::fs::remove_dir_all(&dir).ok();
}

fn workload(
    width: usize,
    height: usize,
    layers: usize,
    count: usize,
) -> (Vec<Command>, Vec<Sprite>, u64) {
    let mut commands = vec![Command::Clear { color: 0 }];
    for layer in 0..layers {
        let color = (layer % 7 + 1) as u8;
        // Sparse overlay band instead of opaque full-screen fill: software
        // raster still executes every rect command.
        commands.push(Command::Rect {
            x: 0,
            y: (layer as i32 * 3) % height as i32,
            w: width as i32,
            h: (height / 8) as i32,
            color,
        });
    }
    for i in 0..count {
        commands.push(Command::Spr {
            index: (i % 3) as u32,
            x: ((i * 73) % width.max(1)) as i32,
            y: ((i * 37) % height.max(1)) as i32,
            flipx: i % 2 == 0,
            flipy: i % 5 == 0,
            label: None,
        });
    }
    let mut sprites = Vec::new();
    for idx in 0..3u8 {
        let mut pixels = vec![api::TRANSPARENT; 16 * 16];
        for (i, p) in pixels.iter_mut().enumerate() {
            if !(i as u8 + idx * 5).is_multiple_of(4) {
                *p = (idx + 2 + (i % 9) as u8) % 16;
            }
        }
        sprites.push(Sprite {
            width: 16,
            height: 16,
            pixels,
        });
    }
    let mut hasher = 0xcbf29ce484222325u64;
    for c in &commands {
        hasher = hasher.wrapping_mul(0x100000001b3) ^ format!("{c:?}").len() as u64;
    }
    (commands, sprites, hasher)
}

#[test]
#[ignore = "study measurement; run with --release --ignored --nocapture"]
fn measure_software_limit_across_supported_resolutions() {
    let frames = 30u64;
    for (w, h) in [(320, 180), (640, 360), (1280, 720), (1920, 1080)] {
        let (commands, sprites, seed_mix) = workload(w, h, 32, 1000);
        let mut renderer = SoftwareRenderer::with_size(Palette::default(), w, h);
        let start = Instant::now();
        let mut hash = 0u64;
        for _ in 0..frames {
            renderer.draw(&commands, &sprites).unwrap();
            hash = renderer.frame_hash();
        }
        let ms = start.elapsed().as_secs_f64() * 1000.0 / frames as f64;
        println!(
            "software_limit resolution={w}x{h} sprites=1000 layers=32 frames={frames} frame_ms={ms:.2} hash={hash:016x} scene_mix={seed_mix}"
        );
    }
    // Worst-case overdraw inside a supported resolution: 48 full-screen
    // passes (stacked translucent/effect layers approximated by opaque rects
    // because the software raster has no blend) + 1000 sprites + hash.
    let w = 1920usize;
    let h = 1080usize;
    let (mut commands, sprites, _) = workload(w, h, 0, 1000);
    for layer in 0..48 {
        commands.insert(
            1,
            Command::Rect {
                x: 0,
                y: 0,
                w: w as i32,
                h: h as i32,
                color: (layer % 16) as u8,
            },
        );
    }
    let mut renderer = SoftwareRenderer::with_size(Palette::default(), w, h);
    let start = Instant::now();
    let mut hash = 0u64;
    for _ in 0..frames {
        renderer.draw(&commands, &sprites).unwrap();
        hash = renderer.frame_hash();
    }
    println!(
        "software_limit_overdraw resolution=1920x1080 layers=48 sprites=1000 frames={frames} frame_ms={:.2} hash={hash:016x}",
        start.elapsed().as_secs_f64() * 1000.0 / frames as f64
    );
    // Large transparent sprites at the maximum supported pixel budget:
    // 2000x2000 = 4,000,000 px is accepted by validate_resolution.
    for (w, h, side) in [
        (1920usize, 1080usize, 128u32),
        (1920, 1080, 160),
        (2000, 2000, 128),
        (2000, 2000, 160),
    ] {
        let mut pixels = vec![api::TRANSPARENT; (side * side) as usize];
        for (i, p) in pixels.iter_mut().enumerate() {
            if i % 5 != 0 {
                *p = (i % 16) as u8;
            }
        }
        let sprites = [Sprite {
            width: side,
            height: side,
            pixels,
        }];
        let mut commands = vec![Command::Clear { color: 0 }];
        for i in 0..1000 {
            commands.push(Command::Spr {
                index: 0,
                x: ((i * 73) % w) as i32 - side as i32 / 2,
                y: ((i * 37) % h) as i32 - side as i32 / 2,
                flipx: i % 2 == 0,
                flipy: i % 3 == 0,
                label: None,
            });
        }
        let mut renderer = SoftwareRenderer::with_size(Palette::default(), w, h);
        let start = Instant::now();
        let mut hash = 0u64;
        for _ in 0..frames {
            renderer.draw(&commands, &sprites).unwrap();
            hash = renderer.frame_hash();
        }
        println!(
            "software_limit_sprites resolution={w}x{h} sprites=1000 sprite={side}x{side} frames={frames} frame_ms={:.2} hash={hash:016x}",
            start.elapsed().as_secs_f64() * 1000.0 / frames as f64
        );
    }
    // Also capture pure clear+hash cost at 1080p (no sprites/overlays).
    let mut renderer = SoftwareRenderer::with_size(Palette::default(), 1920, 1080);
    let commands = [Command::Clear { color: 0 }];
    let start = Instant::now();
    for _ in 0..frames {
        renderer.draw(&commands, &[]).unwrap();
        std::hint::black_box(renderer.frame_hash());
    }
    println!(
        "software_limit_clear_1080p frame_ms={:.2}",
        start.elapsed().as_secs_f64() * 1000.0 / frames as f64
    );
}
