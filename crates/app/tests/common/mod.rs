#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

pub fn engine() -> &'static str {
    env!("CARGO_BIN_EXE_engine")
}

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p4-{}-{name}-{}",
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

/// Projeto mínimo sem cena: `load/update/draw` básicos.
pub fn project(dir: &Path, update: &str) {
    write(dir, "engine.toml", "name = \"p4\"\n");
    write(
        dir,
        "main.luau",
        &format!(
            "--!strict\nlocal e: number = 0\nfunction load() e = ent.new(\"player\", 10, 10) end\nfunction update(dt: number)\n{update}\nend\nfunction draw()\n  gfx.clear(0)\nend\n"
        ),
    );
}

pub fn run_engine(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(engine())
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

pub fn hello() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .unwrap()
        .join("examples")
        .join("hello")
}

pub fn bomberman() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .unwrap()
        .join("examples")
        .join("bomberman")
}
