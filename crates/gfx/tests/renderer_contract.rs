//! O renderer de referência cumpre o mesmo contrato que um fake (#19/#21).

use api::{Command, Renderer, Sprite};
use gfx::{Palette, SoftwareRenderer};

#[test]
fn software_renderer_is_deterministic_through_the_trait() {
    let sprites = [Sprite::solid(2, 2, 3)];
    let commands = [
        Command::Clear { color: 1 },
        Command::Rect {
            x: 0,
            y: 0,
            w: 2,
            h: 2,
            color: 2,
        },
    ];

    let mut first = SoftwareRenderer::new(Palette::default());
    first.draw(&commands, &sprites).expect("software renderer");
    let hash = first.frame_hash();

    let mut second = SoftwareRenderer::new(Palette::default());
    second.draw(&commands, &sprites).expect("software renderer");
    assert_eq!(hash, second.frame_hash());
}

#[test]
fn software_renderer_saves_png_through_the_trait() {
    let mut renderer = SoftwareRenderer::new(Palette::default());
    renderer
        .draw(&[Command::Clear { color: 4 }], &[])
        .expect("software renderer");

    let out = std::env::temp_dir().join("genflust-renderer-contract.png");
    renderer.save_png(&out).expect("save png");
    assert!(out.exists());
    std::fs::remove_file(out).ok();
}
