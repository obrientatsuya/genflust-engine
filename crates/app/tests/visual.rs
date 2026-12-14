//! Observação visual (ENG-02-08): filmstrip em um PNG e ascii determinístico.

use std::path::PathBuf;
use std::process::Command;

fn engine() -> &'static str {
    env!("CARGO_BIN_EXE_engine")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-visual-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("engine.toml"), "name = \"visual\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"
function update(dt) end
function draw()
    gfx.clear(1)
    gfx.rect(0, 0, 8, 8, 7)
end
"#,
    )
    .unwrap();
    dir
}

#[test]
fn filmstrip_writes_one_wide_png() {
    let dir = scratch("strip");
    let out = Command::new(engine())
        .args(["filmstrip", "--frames", "0,2,4", "--out", "out/strip.png"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let file = std::fs::File::open(dir.join("out/strip.png")).unwrap();
    let reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .unwrap();
    assert_eq!(reader.info().width, 320 * 3);
    assert_eq!(reader.info().height, 180);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn ascii_is_64x18_and_repeatable() {
    let dir = scratch("ascii");
    let run = || {
        Command::new(engine())
            .args(["ascii", "--frame", "2"])
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let first = run();
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let text = String::from_utf8(first.stdout).unwrap();
    assert_eq!(text.lines().count(), 18);
    assert!(text.lines().all(|line| line.chars().count() == 64));
    let second = run();
    assert_eq!(text, String::from_utf8(second.stdout).unwrap());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn visual_flags_fail_with_e110() {
    let dir = scratch("invalid");
    let unsorted = Command::new(engine())
        .args(["filmstrip", "--frames", "2,1"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(unsorted.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unsorted.stderr).contains("E110"));

    let wrong = Command::new(engine())
        .args(["ascii", "--frames", "0,1"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(wrong.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("E110"));
    std::fs::remove_dir_all(&dir).ok();
}
