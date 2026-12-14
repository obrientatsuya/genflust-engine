//! Replay de ponta a ponta (ENG-02-07): gravação de inputs, transcript TOON,
//! reaplicação com a seed original e verificação de hash.

use std::path::{Path, PathBuf};
use std::process::Command;

use app::Project;

fn engine() -> &'static str {
    env!("CARGO_BIN_EXE_engine")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-replay-cli-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("engine.toml"), "name = \"replay\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"
function load() end
function update(dt) end
function draw()
    if input.down("right") then
        gfx.rect(0, 0, 8, 8, 1)
    else
        gfx.rect(0, 0, 4, 4, 1)
    end
end
"#,
    )
    .unwrap();
    dir
}

fn recorded(dir: &Path) -> (PathBuf, u64) {
    let out = dir.join("out/inputs.toon");
    let mut project = Project::build(dir, 7).unwrap();
    project.start_recording(&out).unwrap();
    project.queue_input("right", true);
    project.run_frames(1).unwrap();
    project.queue_input("right", false);
    project.run_frames(2).unwrap();
    let hash = project.frame_hash;
    project.finish_recording().unwrap();
    assert!(out.is_file(), "TOON do replay");
    assert!(dir.join("out/inputs.jsonl").is_file(), "JSONL do replay");
    (out, hash)
}

#[test]
fn recorded_inputs_replay_to_same_hash() {
    let dir = scratch("same");
    let (out, hash) = recorded(&dir);

    let run = Command::new(engine())
        .args(["replay", out.to_str().unwrap()])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(stdout.contains("replay"), "saída do replay: {stdout}");
    assert!(
        stdout.contains(&format!("{hash:016x}")),
        "hash esperado na saída: {stdout}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn replay_rejects_hash_seed_and_malformed_transcript() {
    let dir = scratch("invalid");
    let (out, _) = recorded(&dir);

    let seed = Command::new(engine())
        .args(["replay", out.to_str().unwrap(), "--seed", "8"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(seed.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&seed.stderr).contains("E108"));

    let text = std::fs::read_to_string(&out).unwrap();
    let tampered = text.replace(
        &text
            .lines()
            .find(|line| line.starts_with("hash:"))
            .unwrap()
            .to_string(),
        "hash: 0000000000000000",
    );
    std::fs::write(&out, tampered).unwrap();
    let hash = Command::new(engine())
        .args(["replay", out.to_str().unwrap()])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(hash.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&hash.stderr).contains("E109"));

    let bad = dir.join("bad.toon");
    std::fs::write(
        &bad,
        "seed: 1\nframes: 1\ninputs[1]{frame,key,action}:\n  9,bad/x,down\n",
    )
    .unwrap();
    let malformed = Command::new(engine())
        .args(["replay", bad.to_str().unwrap()])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(malformed.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&malformed.stderr).contains("E108"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn run_record_flags_write_and_replay_default_path() {
    let dir = scratch("flags");
    let record = Command::new(engine())
        .args(["run", "--frames", "2", "--record"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        record.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&record.stderr)
    );
    assert!(dir.join("out/inputs.toon").is_file());
    let replay = Command::new(engine())
        .args(["replay", "out/inputs.toon"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        replay.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&replay.stderr)
    );
    assert!(String::from_utf8_lossy(&replay.stdout).contains("replay"));
    std::fs::remove_dir_all(&dir).ok();
}
