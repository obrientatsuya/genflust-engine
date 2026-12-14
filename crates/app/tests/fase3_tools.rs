//! Ferramentas da fase 3: cycle não aprova projeto quebrado, test reporta
//! expectativa e `new` nunca sobrescreve.

use std::path::{Path, PathBuf};
use std::process::Command;

fn engine() -> &'static str {
    env!("CARGO_BIN_EXE_engine")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-fase3-tools-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn project(dir: &Path, update: &str) {
    std::fs::write(dir.join("engine.toml"), "name = \"tools\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        format!(
            "local e\nfunction load() e = ent.new(\"player\", 1, 2) end\nfunction update(dt)\n{update}\nend\nfunction draw() end\n"
        ),
    )
    .unwrap();
}

#[test]
fn cycle_fails_when_project_has_no_tests_but_breaks() {
    let dir = scratch("broken");
    project(&dir, "  error(\"boom\")");
    let out = Command::new(engine())
        .arg("cycle")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "cycle não pode aprovar projeto quebrado"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("E050") || stderr.contains("failed"),
        "diagnóstico do projeto quebrado: {stderr}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn test_expect_success_and_failure() {
    let dir = scratch("expect");
    project(&dir, "");
    let ok = Command::new(engine())
        .args(["test", "--expect", "count.player==1 @frame 1"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        ok.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let bad = Command::new(engine())
        .args(["test", "--expect", "count.player==99 @frame 1"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("failed"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn snapshot_cli_saves_and_restores() {
    let dir = scratch("snapshot");
    project(&dir, "");
    let save = Command::new(engine())
        .args(["snapshot", "save", "out/snap.toml", "--frames", "2"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        save.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&save.stderr)
    );
    let restore = Command::new(engine())
        .args(["snapshot", "restore", "out/snap.toml"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        restore.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&restore.stderr)
    );
    assert!(String::from_utf8_lossy(&restore.stdout).contains("snapshot"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn new_refuses_to_overwrite_and_generated_project_cycles() {
    let dir = scratch("new");
    let first = Command::new(engine())
        .args(["new", "demo"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(first.status.code(), Some(0));
    let second = Command::new(engine())
        .args(["new", "demo"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(second.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&second.stderr).contains("E121"));

    let cycle = Command::new(engine())
        .arg("cycle")
        .current_dir(dir.join("demo"))
        .output()
        .unwrap();
    assert_eq!(
        cycle.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&cycle.stderr)
    );
    assert!(String::from_utf8_lossy(&cycle.stdout).contains("cycle: ok"));
    std::fs::remove_dir_all(&dir).ok();
}
