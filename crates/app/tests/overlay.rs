//! Overlay de depuração (ENG-02-09): visual muda, simulação não.

use std::path::PathBuf;
use std::process::Command;

use app::Project;

fn engine() -> &'static str {
    env!("CARGO_BIN_EXE_engine")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-overlay-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("engine.toml"), "name = \"overlay\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"
function load()
    ent.new("player", 16, 16)
end
function update(dt) end
function draw() gfx.clear(0) end
"#,
    )
    .unwrap();
    dir
}

#[test]
fn overlay_changes_pixels_but_not_world() {
    let dir = scratch("pixels");
    let plain = Command::new(engine())
        .args(["screenshot", "--frames", "2", "--out", "plain.png"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let over = Command::new(engine())
        .args([
            "screenshot",
            "--frames",
            "2",
            "--overlay",
            "--select",
            "4294967296",
            "--out",
            "over.png",
        ])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(plain.status.code(), Some(0));
    assert_eq!(
        over.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&over.stderr)
    );
    let a = std::fs::read(dir.join("plain.png")).unwrap();
    let b = std::fs::read(dir.join("over.png")).unwrap();
    assert_ne!(a, b, "overlay precisa aparecer no PNG");

    let world_of = |project: &Project| {
        let world = project.world.lock().unwrap();
        world
            .active()
            .into_iter()
            .map(|entity| {
                let name = world.name(entity).unwrap().map(str::to_string);
                let pos = world.pos(entity).unwrap();
                (entity.raw(), name, pos)
            })
            .collect::<Vec<_>>()
    };
    let mut without = Project::build(&dir, 42).unwrap();
    without.run_frames(2).unwrap();
    let mut with = Project::build(&dir, 42).unwrap();
    with.set_overlay(None);
    with.run_frames(2).unwrap();
    assert_eq!(world_of(&without), world_of(&with));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn overlay_modes_and_invalid_combination() {
    let dir = scratch("modes");
    for args in [
        vec!["run", "--frames", "2", "--overlay"],
        vec!["ascii", "--frame", "2", "--overlay"],
        vec![
            "filmstrip",
            "--frames",
            "0,1",
            "--overlay",
            "--out",
            "strip.png",
        ],
    ] {
        let out = Command::new(engine())
            .args(&args)
            .current_dir(&dir)
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let invalid = Command::new(engine())
        .args(["profile", "--overlay"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("E110"));
    std::fs::remove_dir_all(&dir).ok();
}
