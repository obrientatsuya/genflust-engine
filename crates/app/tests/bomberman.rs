//! Bomberman da fase 3: check, determinismo e replay do exemplo.

use std::path::{Path, PathBuf};
use std::process::Command;

fn engine() -> &'static str {
    env!("CARGO_BIN_EXE_engine")
}

fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("bomberman")
        .canonicalize()
        .unwrap()
}

fn shot(out: &str, seed: &str) -> Vec<u8> {
    let result = Command::new(engine())
        .args(["screenshot", "--frames", "10", "--seed", seed, "--out", out])
        .current_dir(project())
        .output()
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    std::fs::read(project().join(out)).unwrap()
}

#[test]
fn bomberman_check_and_determinism() {
    let check = Command::new(engine())
        .arg("check")
        .current_dir(project())
        .output()
        .unwrap();
    assert_eq!(
        check.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );

    let first = shot("out/det-a.png", "42");
    let second = shot("out/det-b.png", "42");
    let other = shot("out/det-c.png", "43");
    assert_eq!(first, second, "mesma seed = mesmo PNG");
    assert_ne!(first, other, "seed diferente muda o mapa");
    std::fs::remove_file(project().join("out/det-a.png")).ok();
    std::fs::remove_file(project().join("out/det-b.png")).ok();
    std::fs::remove_file(project().join("out/det-c.png")).ok();
}

#[test]
fn bomberman_input_replay_changes_hash() {
    let dir = project().join("out");
    std::fs::create_dir_all(&dir).unwrap();
    let plain = dir.join("inputs-toon");
    std::fs::write(
        &plain,
        "seed: 42\nframes: 20\ninputs[0]{frame,key,action}:\n",
    )
    .unwrap();
    let with_input = dir.join("inputs-right.toon");
    std::fs::write(
        &with_input,
        "seed: 42\nframes: 20\ninputs[1]{frame,key,action}:\n  0,right,down\n",
    )
    .unwrap();

    let run = |path: &Path| {
        let result = Command::new(engine())
            .args(["replay", path.to_str().unwrap()])
            .current_dir(project())
            .output()
            .unwrap();
        assert_eq!(
            result.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout).unwrap()
    };
    let a = run(&plain);
    let b = run(&with_input);
    assert_ne!(a, b, "input de movimento deve mudar o hash");
    std::fs::remove_file(plain).ok();
    std::fs::remove_file(with_input).ok();
}
