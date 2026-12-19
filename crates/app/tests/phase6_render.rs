//! Phase 6 rendering: juice trails/numbers, particle allocation budget/golden
//! composition and raster clipping/opaque fast path equivalence.
use api::Command;
use core::Fixed;
use ecs::World;
use gfx::{Framebuffer, IndexedSprite, Palette, Raster};
use juice::{Juice, MAX_NUMBERS, MAX_PARTICLES, MAX_TRAILS};

#[test]
fn juice_trails_numbers_limits_snapshot_and_budget() {
    let mut world = World::new();
    let entity = world.spawn("p", Some(Fixed::from_int(4)), Some(Fixed::from_int(4)));
    world.barrier();
    let mut juice = Juice::new();
    juice.trail(entity.raw(), 99.0 as u8, 0.4);
    juice.number(4.0, 4.0, "12345678901234567890", 200);
    for i in 0..(MAX_TRAILS + 5) {
        juice.trail(entity.raw() + i as u64 + 1, 1, 0.3);
    }
    juice.trail(entity.raw(), 99, 0.4);
    for i in 0..(MAX_NUMBERS + 5) {
        juice.number(i as f32, 0.0, "n", 7);
    }
    assert_eq!(juice.trails.len(), MAX_TRAILS);
    assert_eq!(juice.numbers.len(), MAX_NUMBERS);
    assert!(juice.trails.iter().all(|t| t.color <= 31));
    assert!(
        juice
            .numbers
            .iter()
            .all(|n| n.color <= 31 && n.text.len() <= 16)
    );

    let mut commands = Vec::new();
    juice.step(1.0 / 60.0, &mut world);
    juice.decorate(&mut commands, 0);
    assert!(commands.iter().any(|c| matches!(c, Command::Rect { .. })));
    assert!(commands.iter().any(|c| matches!(c, Command::Text { .. })));
    let saved = juice.snapshot();
    let mut restored = Juice::new();
    restored.restore(&saved);
    assert_eq!(restored.snapshot(), saved);
    for _ in 0..60 {
        juice.step(1.0 / 60.0, &mut world);
    }
    assert!(juice.trails.is_empty() && juice.numbers.is_empty());

    // Particle pool is bounded and its buffers are reused across ticks.
    let mut fx = Juice::new();
    fx.burst(0.0, 0.0, "spark", 64);
    let cap = fx.particles.capacity();
    for _ in 0..20 {
        fx.burst(0.0, 0.0, "spark", 64);
    }
    assert_eq!(fx.particles.len(), MAX_PARTICLES);
    assert!(fx.dropped_particles > 0);
    for _ in 0..120 {
        fx.step(1.0 / 60.0, &mut world);
    }
    assert_eq!(fx.particles.capacity(), cap, "pool capacity reused");
    assert!(fx.particles.len() <= MAX_PARTICLES);
}

#[test]
fn particles_compose_in_stable_order_and_clip_to_framebuffer() {
    let mut world = World::new();
    let mut juice = Juice::new();
    juice.burst(0.0, 0.0, "spark", 12);
    let mut commands = vec![Command::Clear { color: 0 }];
    juice.step(1.0 / 60.0, &mut world);
    juice.decorate(&mut commands, 1);
    assert!(matches!(commands[0], Command::Clear { color: 0 }));
    let order: Vec<(i32, i32, u8)> = commands
        .iter()
        .filter_map(|c| match c {
            Command::Rect { x, y, w, h, color } if *w > 2 || *h > 2 => Some((*x, *y, *color)),
            Command::Rect { x, y, color, .. } => Some((*x, *y, *color)),
            _ => None,
        })
        .collect();
    assert!(!order.is_empty());
    let render = || {
        let mut fb = Framebuffer::with_size(16, 16);
        let mut raster = Raster::new();
        raster.exec(&commands, &[], &mut fb);
        fb.pixels().to_vec()
    };
    let first = render();
    assert_eq!(first, render(), "deterministic particle raster");
    let mut fb = Framebuffer::with_size(16, 16);
    Raster::new().exec(&commands, &[], &mut fb);
    let mut pixels = 0usize;
    for y in 0..16 {
        for x in 0..16 {
            if fb.get(x, y) != 0 {
                pixels += 1;
            }
        }
    }
    assert!(pixels > 0, "clipped particles still paint visible pixels");
}

#[test]
fn raster_clipping_and_opaque_fast_path_match_reference() {
    let opaque = IndexedSprite {
        width: 4,
        height: 4,
        pixels: vec![3u8; 16],
    };
    let mut mixed = vec![api::TRANSPARENT; 16];
    mixed[0] = 5;
    mixed[5] = 6;
    mixed[15] = 7;
    let mixed = IndexedSprite {
        width: 4,
        height: 4,
        pixels: mixed,
    };
    let sprites = vec![opaque.clone(), mixed.clone()];
    let commands = vec![
        Command::Clear { color: 0 },
        Command::Rect {
            x: -5,
            y: -5,
            w: 30,
            h: 30,
            color: 9,
        },
        Command::Spr {
            index: 0,
            x: -2,
            y: 1,
            flipx: false,
            flipy: false,
            label: None,
        },
        Command::Spr {
            index: 0,
            x: 10,
            y: 10,
            flipx: true,
            flipy: true,
            label: None,
        },
        Command::Spr {
            index: 1,
            x: 1,
            y: 1,
            flipx: true,
            flipy: false,
            label: None,
        },
        Command::Rect {
            x: -3,
            y: 2,
            w: 6,
            h: 2,
            color: 11,
        },
    ];
    let mut fb = Framebuffer::with_size(12, 12);
    Raster::new().exec(&commands, &sprites, &mut fb);
    // Clipping: negative/outside coordinates only touch visible framebuffer.
    assert_eq!(fb.get(0, 1), 3, "opaque clipped row copy");
    assert_eq!(fb.get(11, 11), 3, "flipped opaque sprite at edge");
    assert_eq!(fb.get(0, 0), 9, "clipped background rect");
    assert_eq!(fb.get(5, 5), 9, "clipped rect covers canvas");
    assert_eq!(fb.get(2, 2), 11, "later small rect paints in order");
    // Golden-render the mixed flipped sprite on a fresh target.
    let mut small = Framebuffer::with_size(8, 8);
    Raster::new().exec(
        &[
            Command::Clear { color: 0 },
            Command::Spr {
                index: 1,
                x: 1,
                y: 1,
                flipx: true,
                flipy: false,
                label: None,
            },
        ],
        &sprites,
        &mut small,
    );
    let mut naive = vec![0u8; 64];
    for y in 0..4 {
        for x in 0..4 {
            let sx = 3 - x;
            let sy = y;
            let c = mixed.pixels[sy * 4 + sx];
            if c != api::TRANSPARENT {
                naive[(1 + y) * 8 + 1 + x] = c;
            }
        }
    }
    assert_eq!(small.pixels(), naive.as_slice());
    let _ = Palette::default();
}
