//! Custom sprite creation, PSD/PNG import, expanded palettes and auto-config.
mod common;

use common::{scratch, write};
use editor_core::{EditSession, ShellState, Tool};
use gfx::{Palette, Rgba};

fn empty_project(name: &str) -> std::path::PathBuf {
    let dir = scratch(name);
    write(&dir, "engine.toml", "name = \"ed_import\"\n");
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() end\n",
    );
    dir
}

fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(rgba).unwrap();
    }
    out
}

fn raw_rgb_psd(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    let mut d = Vec::new();
    d.extend_from_slice(b"8BPS");
    d.extend_from_slice(&1u16.to_be_bytes());
    d.extend_from_slice(&[0u8; 6]);
    d.extend_from_slice(&3u16.to_be_bytes());
    d.extend_from_slice(&height.to_be_bytes());
    d.extend_from_slice(&width.to_be_bytes());
    d.extend_from_slice(&8u16.to_be_bytes());
    d.extend_from_slice(&3u16.to_be_bytes());
    d.extend_from_slice(&0u32.to_be_bytes());
    d.extend_from_slice(&0u32.to_be_bytes());
    d.extend_from_slice(&0u32.to_be_bytes());
    d.extend_from_slice(&0u16.to_be_bytes());
    d.extend_from_slice(rgb);
    d
}

#[test]
fn blank_sprite_custom_size_and_frames_persists_strip_and_layers() {
    let dir = empty_project("blank-frames");
    let mut session = EditSession::create_blank_frames(&dir, "hero", 24, 16, 3).unwrap();
    assert_eq!((session.width(), session.height()), (24, 16));
    assert_eq!(session.frame_count(), 3);
    session.set_color(1).unwrap();
    session.tool = Tool::Pencil;
    session.pointer_down(2, 3).unwrap();
    session.pointer_up().unwrap();
    session.save().unwrap();

    let reopened = EditSession::open(&dir, "hero").unwrap();
    assert_eq!((reopened.width(), reopened.height()), (24, 16));
    assert_eq!(reopened.frame_count(), 3);
    assert_eq!(reopened.doc.meta.frame_width, Some(24));
    assert_eq!(reopened.doc.meta.frame_height, Some(16));
    assert_eq!(reopened.frames[0][0][3 * 24 + 2], 1);
    let (pw, ph, _) = gfx::read_rgb(&dir.join("assets/hero.png")).unwrap();
    assert_eq!((pw, ph), (72, 16), "3 frames exported as horizontal strip");
    assert!(EditSession::create_blank_frames(&dir, "hero", 8, 8, 1).is_err());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn png_import_extends_palette_over_32_and_saves_without_manual_config() {
    let dir = empty_project("import-png");
    let colors: Vec<(u8, u8, u8)> = (0..40u8)
        .map(|i| {
            (
                i.wrapping_mul(6).wrapping_add(3),
                241,
                251u8.wrapping_sub(i),
            )
        })
        .collect();
    let default = Palette::default();
    let expected_new = colors
        .iter()
        .filter(|&&(r, g, b)| default.exact_index(Rgba::rgb(r, g, b)).is_none())
        .count();
    let mut rgba = Vec::new();
    for &(r, g, b) in &colors {
        rgba.extend_from_slice(&[r, g, b, 255]);
    }
    let png_path = dir.join("source.png");
    std::fs::write(&png_path, encode_rgba_png(40, 1, &rgba)).unwrap();

    let (mut session, summary) =
        EditSession::create_imported_frames(&dir, "many_colors", &png_path, 1).unwrap();
    assert_eq!((summary.width, summary.height, summary.frames), (40, 1, 1));
    assert_eq!(summary.added_colors, expected_new);
    assert_eq!(session.doc.palette.len(), 32 + expected_new);
    session.save().unwrap();

    let cfg = std::fs::read_to_string(dir.join("engine.toml")).unwrap();
    assert!(cfg.contains("palette = \"palette.txt\""), "{cfg}");
    let palette_text = std::fs::read_to_string(dir.join("palette.txt")).unwrap();
    assert_eq!(palette_text.lines().count(), 32 + expected_new);

    let mut reopened = EditSession::open(&dir, "many_colors").unwrap();
    assert_eq!(reopened.doc.palette.len(), 32 + expected_new);
    let first = colors[0];
    let idx = reopened.active_pixels()[0] as usize;
    let c = reopened.doc.palette.colors[idx];
    assert_eq!((c.r, c.g, c.b), first);

    // Palette indices above 31 are selectable and editable/saveable.
    let high = 35usize.min(reopened.doc.palette.len() - 1);
    reopened.set_color(high as u8).unwrap();
    reopened.edit_color(high, Rgba::rgb(1, 2, 3)).unwrap();
    reopened.save().unwrap();
    let again = EditSession::open(&dir, "many_colors").unwrap();
    assert_eq!(again.doc.palette.colors[high], Rgba::rgb(1, 2, 3));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn psd_import_splits_sheet_frames_and_shell_actions_work() {
    let dir = empty_project("import-psd");
    // 4x2 RGB PSD split into 2 frames (2x2 each), planar channel order.
    let width = 4u32;
    let height = 2u32;
    let mut r = Vec::new();
    let mut g = Vec::new();
    let mut b = Vec::new();
    for i in 0..(width * height) as u8 {
        r.push(10 + i);
        g.push(80 + i);
        b.push(160 + i);
    }
    let mut rgb = Vec::new();
    rgb.extend_from_slice(&r);
    rgb.extend_from_slice(&g);
    rgb.extend_from_slice(&b);
    let psd_path = dir.join("sheet.psd");
    std::fs::write(&psd_path, raw_rgb_psd(width, height, &rgb)).unwrap();

    let state_dir = dir.clone();
    let mut shell = EditSession::create_blank_frames(&state_dir, "seed", 4, 4, 1)
        .and_then(|mut s| {
            s.save()?;
            Ok(s)
        })
        .map(|_| ShellState::open(&state_dir, "seed").unwrap())
        .unwrap();

    let summary = shell.import_sprite("psd_hero", &psd_path, 2).unwrap();
    assert_eq!((summary.width, summary.height, summary.frames), (2, 2, 2));
    assert_eq!(shell.document.name, "psd_hero");
    assert_eq!(shell.session.frame_count(), 2);
    assert!(shell.workspace.sprites.contains(&"psd_hero".to_string()));
    let (pw, ph, _) = gfx::read_rgb(&dir.join("assets/psd_hero.png")).unwrap();
    assert_eq!((pw, ph), (4, 2));

    shell.new_sprite("blank_one", 12, 10, 2).unwrap();
    assert_eq!(shell.document.name, "blank_one");
    assert_eq!((shell.document.width, shell.document.height), (12, 10));
    assert_eq!(shell.session.frame_count(), 2);
    let before_len = shell.session.doc.palette.colors.len();
    let added = shell.add_palette_color_rgb(4, 5, 6).unwrap();
    assert!(added as usize >= before_len);
    shell.edit_color_rgb(1, 9, 8, 7).unwrap();
    shell.save().unwrap();
    let reopened = EditSession::open(&dir, "blank_one").unwrap();
    assert_eq!(reopened.doc.palette.colors[1], Rgba::rgb(9, 8, 7));
    assert!(reopened.doc.palette.len() >= before_len);
    shell.set_project_resolution(480, 270).unwrap();
    let cfg = std::fs::read_to_string(dir.join("engine.toml")).unwrap();
    assert!(cfg.contains("resolution = [480, 270]"), "{cfg}");
    std::fs::remove_dir_all(&dir).ok();
}
