#![allow(dead_code)]
use std::path::{Path, PathBuf};

use editor_core::EditSession;
use gfx::Palette;

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-editor7-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn write(dir: &Path, rel: &str, body: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
}

/// Projeto mínimo com `assets/hero.png` do tamanho dado e sidecar curto.
pub fn project_with(
    name: &str,
    width: u32,
    height: u32,
    pixels: &[u8],
    extra_toml: &str,
) -> PathBuf {
    let dir = scratch(name);
    write(
        &dir,
        "engine.toml",
        "name = \"ed7\"\nscene = \"scenes/main.toml\"\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.spr(\"hero\", 0, 0) end\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"e\"\ntags = [\"e\"]\n[entities.components.transform]\nx = 0\ny = 0\n[entities.components.sprite]\nasset = \"hero\"\n",
    );
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    gfx::write_indexed_rgba_png(
        width as usize,
        height as usize,
        pixels,
        &Palette::default(),
        &dir.join("assets/hero.png"),
    )
    .unwrap();
    write(
        &dir,
        "assets/hero.toml",
        &format!("frames = 1\nfps = 8\n{extra_toml}"),
    );
    dir
}

pub fn blank_project(name: &str, width: u32, height: u32) -> PathBuf {
    let pixels = vec![editor_core::TRANSPARENT; (width * height) as usize];
    project_with(name, width, height, &pixels, "")
}

pub fn open(name: &str, width: u32, height: u32) -> (PathBuf, EditSession) {
    let dir = blank_project(name, width, height);
    let session = EditSession::open(&dir, "hero").unwrap();
    (dir, session)
}

pub fn pixel(session: &EditSession, x: u32, y: u32) -> u8 {
    session.active_pixels()[(y * session.width() + x) as usize]
}
