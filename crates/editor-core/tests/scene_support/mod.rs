//! Shared fixtures for phase 9 scene editor tests.
#![allow(dead_code)]
use std::path::{Path, PathBuf};

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p9-{}-{name}-{}",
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

pub fn base_scene() -> &'static str {
    r#"# keep me: scene comment
schema = 1
name = "main"

[[entities]]
key = "player"
preset = "player"
sockets = { hand = [2, 0] }
[entities.components.transform]
x = 48
y = 120

[[entities]]
key = "enemy1"
preset = "enemy"
[entities.components.transform]
x = 83
y = 136
[entities.components.props]
speed = 3

[[entities]]
key = "relay"
preset = "relay"

[[entities]]
key = "door"
[entities.components.transform]
x = 100
y = 100

[[entities]]
key = "spawn_point"
preset = "empty"
tags = ["spawn"]
[entities.components.transform]
x = 10
y = 20

[[entities]]
key = "radio"
tags = ["audio"]
[entities.components.transform]
x = 5
y = 5
[entities.controller]
module = "receiver"
"#
}

pub fn project(name: &str) -> PathBuf {
    let dir = scratch(name);
    write(
        &dir,
        "engine.toml",
        "name = \"p9\"\nscene = \"scenes/main.toml\"\n",
    );
    write(&dir, "scenes/main.toml", base_scene());
    for ctrl in ["player", "enemy", "relay", "receiver"] {
        write(
            &dir,
            &format!("controllers/{ctrl}.luau"),
            "local M = {}\nfunction M.on_message(self, e, name, payload) end\nreturn M\n",
        );
    }
    dir
}
