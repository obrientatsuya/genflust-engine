//! Fase 7 integrada: editor salva arte real (PNG+TOML) e o runtime usa os
//! mesmos dados (tilemap, sockets/metadados, placeholder substituído).
mod common;

use std::path::Path;

use assets::{AssetMeta, TilesetMeta, render_sidecar};
use common::{run_engine, scratch};
use editor_core::{EditSession, TileMapSession, Tool};
use gfx::Palette;

fn write(dir: &Path, rel: &str, body: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
}

fn output(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn tileset_project(name: &str) -> std::path::PathBuf {
    let dir = scratch(name);
    write(&dir, "engine.toml", "name = \"tiles\"\n");
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt: number) end\nfunction draw()\n  gfx.clear(0)\n  gfx.tilemap(\"level\", 0, 0)\nend\n",
    );
    let palette = Palette::default();
    let mut pixels = vec![0u8; 16 * 16];
    for y in 0..16usize {
        for x in 0..16usize {
            let col = (x / 8) as u8;
            let row = (y / 8) as u8;
            pixels[y * 16 + x] = 3 + row * 2 + col;
        }
    }
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    gfx::write_indexed_png(16, 16, &pixels, &palette, &dir.join("assets/hero.png")).unwrap();
    let meta = AssetMeta {
        frames: 1,
        fps: 8,
        tileset: Some(TilesetMeta {
            tile_width: 8,
            tile_height: 8,
            margin_x: 0,
            margin_y: 0,
            spacing: 0,
            first_index: 0,
        }),
        ..AssetMeta::default()
    };
    write(&dir, "assets/hero.toml", &render_sidecar(&meta).unwrap());
    dir
}

#[test]
fn saved_tilemap_passes_check_and_renders_with_runtime_data() {
    let dir = tileset_project("phase7-tilemap");
    let mut map = TileMapSession::create(&dir, "level", "hero", 2, 2).unwrap();
    map.paint_cell(0, 0, 1).unwrap();
    map.paint_cell(1, 0, 2).unwrap();
    map.paint_cell(0, 1, 3).unwrap();
    map.paint_cell(1, 1, 4).unwrap();
    map.save().unwrap();

    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let shot = run_engine(
        &dir,
        &["screenshot", "--frames", "1", "--out", "out/map.png"],
    );
    assert_eq!(shot.status.code(), Some(0), "{}", output(&shot));
    let (w, h, rgb) = gfx::read_rgb(&dir.join("out/map.png")).unwrap();
    assert_eq!((w, h), (320, 180));
    let palette = Palette::default();
    let at = |x: usize, y: usize| {
        let o = (y * w + x) * 3;
        (rgb[o], rgb[o + 1], rgb[o + 2])
    };
    let expect = |i: u8| {
        let c = palette.rgba(i);
        (c.r, c.g, c.b)
    };
    assert_eq!(at(4, 4), expect(3), "tile 1 (slot 0)");
    assert_eq!(at(12, 4), expect(4), "tile 2 (slot 1)");
    assert_eq!(at(4, 12), expect(5), "tile 3 (slot 2)");
    assert_eq!(at(12, 12), expect(6), "tile 4 (slot 3)");

    // Tile fora do recorte falha no check com o mesmo tipo compartilhado.
    write(
        &dir,
        "maps/level.toml",
        "schema = 1\ntileset = \"hero\"\nwidth = 2\nheight = 2\ntiles = [9, 0, 0, 0]\n",
    );
    let bad = run_engine(&dir, &["check"]);
    assert_eq!(bad.status.code(), Some(1), "{}", output(&bad));
    assert!(output(&bad).contains("E153"), "{}", output(&bad));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn tileset_example_demonstrates_exact_autotile_rules_and_passes_gates() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .unwrap()
        .join("examples")
        .join("tileset");
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    let run = run_engine(&dir, &["run", "--frames", "2"]);
    assert_eq!(run.status.code(), Some(0), "{}", output(&run));
    let map = assets::load_tilemap(&dir.join("maps/level.toml")).unwrap();
    assert_eq!(map.autotile.len(), 1);
    assert_eq!(
        map.autotile[0].rules.len(),
        16,
        "exemplo cobre as 16 vizinhanças N/E/S/W"
    );
    let sidecar = assets::load_sidecar(&dir.join("assets/tiles.png"))
        .unwrap()
        .unwrap();
    let ts = sidecar.tileset.unwrap();
    let (w, h) = assets::png_dimensions(&dir.join("assets/tiles.png")).unwrap();
    let warnings = assets::validate_against_tileset(&map, w, h, &ts).unwrap();
    assert!(
        warnings.is_empty(),
        "regra completa não gera aviso: {warnings:?}"
    );
}

#[test]
fn asset_socket_metadata_is_applied_to_runtime_attach_after_validation() {
    let dir = scratch("phase7-socket");
    write(
        &dir,
        "engine.toml",
        "name = \"sock\"\nscene = \"scenes/main.toml\"\n",
    );
    write(
        &dir,
        "main.luau",
        "local attached = false\nlocal p\nlocal c\nfunction load()\n  p = ent.each(\"parent\")[1]\n  c = ent.each(\"child\")[1]\nend\nfunction update(dt: number)\n  if not attached then\n    attached = true\n    ent.attach(c, p, \"hand\")\n  end\nend\nfunction draw() gfx.clear(0) end\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"parent\"\ntags = [\"parent\"]\n[entities.components.transform]\nx = 10\ny = 10\n[entities.components.sprite]\nasset = \"hero\"\n[[entities]]\nkey = \"child\"\ntags = [\"child\"]\n[entities.components.transform]\nx = 0\ny = 0\n",
    );
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    gfx::write_indexed_png(
        4,
        4,
        &[1; 16],
        &Palette::default(),
        &dir.join("assets/hero.png"),
    )
    .unwrap();
    let with_socket = "frames = 1\nfps = 8\n[[socket]]\nname = \"hand\"\nx = 2.0\ny = 0.0\n";
    write(&dir, "assets/hero.toml", with_socket);
    let out = run_engine(&dir, &["run", "--frames", "3"]);
    assert_eq!(out.status.code(), Some(0), "{}", output(&out));

    // Sem o socket no sidecar o mesmo attach falha com E018 (prova a origem).
    write(&dir, "assets/hero.toml", "frames = 1\nfps = 8\n");
    let fail = run_engine(&dir, &["run", "--frames", "3"]);
    assert_eq!(fail.status.code(), Some(1), "{}", output(&fail));
    assert!(output(&fail).contains("E018"), "{}", output(&fail));

    // Metadado espacial inválido (margem > slice) é recusado antes de rodar.
    write(
        &dir,
        "assets/hero.toml",
        "frames = 1\nfps = 8\n[[slice]]\nname = \"box\"\nx = 0\ny = 0\nw = 2\nh = 2\nmargin = [2, 2, 0, 0]\n",
    );
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(1), "{}", output(&check));
    assert!(output(&check).contains("E148"), "{}", output(&check));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn runtime_animation_uses_the_same_evaluator_and_frames_as_editor_preview() {
    let dir = scratch("phase7-anim");
    write(&dir, "engine.toml", "name = \"anim\"\n");
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt: number) end\nfunction draw()\n  gfx.clear(0)\n  gfx.anim(\"hero\", \"walk\", 4, 0, 0)\nend\n",
    );
    let mut session = EditSession::create_blank(&dir, "hero", 4, 4).unwrap();
    session.tool = Tool::RectFilled;
    for frame in 0..3 {
        if frame > 0 {
            session.add_frame().unwrap();
        }
        session.set_color(5 + frame).unwrap();
        session.pointer_down(0, 0).unwrap();
        session.pointer_move(3, 3).unwrap();
        session.pointer_up().unwrap();
    }
    session.set_frame_duration(0, 2).unwrap();
    session.set_frame_duration(1, 3).unwrap();
    session.set_frame_duration(2, 1).unwrap();
    session
        .set_animation("walk", 0, 2, 8, assets::LoopMode::PingPong)
        .unwrap();
    session.save().unwrap();
    assert_eq!(
        session
            .preview_at_tick(Some("walk"), 4)
            .unwrap()
            .sample
            .frame,
        1
    );
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let shot = run_engine(
        &dir,
        &["screenshot", "--frames", "1", "--out", "out/anim.png"],
    );
    assert_eq!(shot.status.code(), Some(0), "{}", output(&shot));
    let (w, _, rgb) = gfx::read_rgb(&dir.join("out/anim.png")).unwrap();
    let o = (w + 1) * 3;
    let c = Palette::default().rgba(6);
    assert_eq!(
        (rgb[o], rgb[o + 1], rgb[o + 2]),
        (c.r, c.g, c.b),
        "tick 4 em pingpong de durações 2,3,1 cai no frame 1"
    );
    // Fora do tick 4 (tick 9) o mesmo avaliador escolhe frame 0.
    let meta = assets::load_sidecar(&dir.join("assets/hero.png"))
        .unwrap()
        .unwrap();
    let shared = assets::sample_animation(&meta, Some("walk"), 9).unwrap();
    assert_eq!(shared.frame, 0);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn human_flow_draws_requested_asset_and_replaces_placeholder_without_changing_gameplay() {
    let dir = scratch("phase7-flow");
    write(&dir, "engine.toml", "name = \"flow\"\n");
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt: number) end\nfunction draw()\n  gfx.clear(0)\n  gfx.spr(\"hero\", 10, 10)\nend\n",
    );
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let before = run_engine(
        &dir,
        &["screenshot", "--frames", "1", "--out", "out/before.png"],
    );
    assert_eq!(before.status.code(), Some(0), "{}", output(&before));
    let (_, _, before_rgb) = gfx::read_rgb(&dir.join("out/before.png")).unwrap();

    let mut session = EditSession::create_blank(&dir, "hero", 8, 8).unwrap();
    session.set_color(12).unwrap();
    session.tool = Tool::RectFilled;
    session.pointer_down(0, 0).unwrap();
    session.pointer_move(7, 7).unwrap();
    session.pointer_up().unwrap();
    session.save().unwrap();
    assert!(dir.join("assets/hero.png").is_file());
    assert!(dir.join("assets/hero.toml").is_file());

    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    assert!(
        !output(&check).contains("missing_assets"),
        "{}",
        output(&check)
    );
    let after = run_engine(
        &dir,
        &["screenshot", "--frames", "1", "--out", "out/after.png"],
    );
    assert_eq!(after.status.code(), Some(0), "{}", output(&after));
    let (w, _, after_rgb) = gfx::read_rgb(&dir.join("out/after.png")).unwrap();
    assert_ne!(
        before_rgb, after_rgb,
        "placeholder trocado pela arte desenhada"
    );
    let o = (10 * w + 10) * 3;
    let c = Palette::default().rgba(12);
    assert_eq!(
        (after_rgb[o], after_rgb[o + 1], after_rgb[o + 2]),
        (c.r, c.g, c.b)
    );
    let strip = run_engine(
        &dir,
        &["filmstrip", "--frames", "0,1", "--out", "out/strip.png"],
    );
    assert_eq!(strip.status.code(), Some(0), "{}", output(&strip));
    assert!(dir.join("out/strip.png").is_file());
    let run = run_engine(&dir, &["run", "--frames", "2"]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "gameplay continua: {}",
        output(&run)
    );
    std::fs::remove_dir_all(&dir).ok();
}
