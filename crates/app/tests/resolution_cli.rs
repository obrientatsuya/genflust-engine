//! CLI-visible project resolution and headless sprite/import commands.
mod common;

use common::{run_engine, scratch};

fn output(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn new_resolution_flag_sets_project_framebuffer_size() {
    let root = scratch("resolution-new");
    let created = run_engine(&root, &["new", "demo", "--resolution", "480x270"]);
    assert_eq!(created.status.code(), Some(0), "{}", output(&created));
    let proj = root.join("demo");
    let toml = std::fs::read_to_string(proj.join("engine.toml")).unwrap();
    assert!(toml.contains("resolution = [480, 270]"), "{toml}");
    let shot = run_engine(
        &proj,
        &["screenshot", "--frames", "1", "--out", "out/s.png"],
    );
    assert_eq!(shot.status.code(), Some(0), "{}", output(&shot));
    let (w, h, _) = gfx::read_rgb(&proj.join("out/s.png")).unwrap();
    assert_eq!((w, h), (480, 270));

    let rec = run_engine(
        &proj,
        &[
            "record",
            "--frames",
            "2",
            "--fps",
            "10",
            "--out",
            "out/clip.gif",
        ],
    );
    assert_eq!(rec.status.code(), Some(0), "{}", output(&rec));
    let gif = std::fs::read(proj.join("out/clip.gif")).unwrap();
    assert_eq!(&gif[..3], b"GIF");
    assert_eq!(u16::from_le_bytes([gif[6], gif[7]]), 480);
    assert_eq!(u16::from_le_bytes([gif[8], gif[9]]), 270);

    let tpl = run_engine(
        &root,
        &[
            "new",
            "tpl",
            "--template",
            "platformer",
            "--resolution",
            "320x200",
        ],
    );
    assert_eq!(tpl.status.code(), Some(0), "{}", output(&tpl));
    let tpl_toml = std::fs::read_to_string(root.join("tpl/engine.toml")).unwrap();
    assert!(tpl_toml.contains("resolution = [320, 200]"), "{tpl_toml}");

    let wrong = run_engine(&proj, &["check", "--resolution", "320x180"]);
    assert_eq!(wrong.status.code(), Some(2));
    assert!(
        output(&wrong).contains("--resolution is only valid"),
        "{}",
        output(&wrong)
    );

    let bad = run_engine(&root, &["new", "bad", "--resolution", "4x4"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(output(&bad).contains("E026"), "{}", output(&bad));
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn invalid_resolution_in_engine_toml_is_structured_error() {
    let dir = scratch("resolution-bad");
    common::write(&dir, "engine.toml", "name = \"bad\"\nresolution = [2, 2]\n");
    common::write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() end\n",
    );
    let out = run_engine(&dir, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    let text = output(&out);
    assert!(text.contains("E026"), "{text}");
    std::fs::remove_dir_all(&dir).ok();
}

#[cfg(feature = "editor")]
#[test]
fn edit_sprite_creates_and_imports_headless_with_flags() {
    let dir = scratch("edit-create");
    common::project(&dir, "");
    let created = run_engine(
        &dir,
        &["edit", "sprite", "hero", "--size", "24x16", "--frames", "3"],
    );
    assert_eq!(created.status.code(), Some(0), "{}", output(&created));
    assert!(dir.join("assets/hero.png").is_file());
    assert!(dir.join("assets/hero.toml").is_file());
    let again = run_engine(&dir, &["edit", "sprite", "hero", "--size", "8x8"]);
    assert_eq!(again.status.code(), Some(1));
    assert!(output(&again).contains("E151"), "{}", output(&again));

    // Build a tiny 2-color RGBA PNG and import it headlessly.
    let mut rgba = Vec::new();
    for (r, g, b) in [(11u8, 22u8, 33u8), (200, 10, 90), (1, 240, 50), (7, 8, 9)] {
        rgba.extend_from_slice(&[r, g, b, 255]);
    }
    let mut png_bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut png_bytes, 2, 2);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(&rgba).unwrap();
    }
    let source = dir.join("source.png");
    std::fs::write(&source, png_bytes).unwrap();
    let imported = run_engine(
        &dir,
        &[
            "edit",
            "sprite",
            "imported",
            "--import",
            "source.png",
            "--frames",
            "1",
        ],
    );
    assert_eq!(imported.status.code(), Some(0), "{}", output(&imported));
    let assets = run_engine(&dir, &["assets"]);
    assert!(output(&assets).contains("imported"), "{}", output(&assets));
    std::fs::remove_dir_all(&dir).ok();
}
