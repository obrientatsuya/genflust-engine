//! Medição headless (ENG-02-09): profile por fase e bench com hash estável.

use std::path::PathBuf;
use std::process::Command;

use app::Project;

fn engine() -> &'static str {
    env!("CARGO_BIN_EXE_engine")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-profile-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("engine.toml"), "name = \"profile\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "function update(dt) end\nfunction draw() gfx.clear(3) end\n",
    )
    .unwrap();
    dir
}

#[test]
fn profile_reports_phases_and_hash() {
    let dir = scratch("profile");
    let mut project = Project::build(&dir, 42).unwrap();
    project.run_frames(4).unwrap();
    let hash = format!("{:016x}", project.frame_hash);

    let out = Command::new(engine())
        .args(["profile", "--frames", "4"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("profile[1]{frames,frame_ms,barrier_ms,tick_ms,raster_ms,hash_ms,hash}")
    );
    assert!(stdout.contains(&hash), "hash no profile: {stdout}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn bench_is_stable_for_same_seed() {
    let dir = scratch("bench");
    let run = || {
        Command::new(engine())
            .args(["bench", "--frames", "4"])
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let first = run();
    let second = run();
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let one = String::from_utf8(first.stdout).unwrap();
    let two = String::from_utf8(second.stdout).unwrap();
    assert!(one.contains("bench[1]{frames,fps,frame_ms,hash}"));
    assert_eq!(
        one.lines().last().unwrap_or_default().matches(',').count(),
        3
    );
    let hash = |text: &str| {
        text.lines()
            .last()
            .unwrap_or_default()
            .split(',')
            .next_back()
            .unwrap_or_default()
            .to_string()
    };
    assert_eq!(hash(&one), hash(&two));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn profile_rejects_frame_flag() {
    let dir = scratch("invalid");
    let out = Command::new(engine())
        .args(["profile", "--frame", "1"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("E110"));
    std::fs::remove_dir_all(&dir).ok();
}
