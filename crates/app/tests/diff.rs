//! Diff de imagens (ENG-02-10): pixels alterados, bbox e PNG visual.

use std::io::BufReader;
use std::path::PathBuf;
use std::process::Command;

fn engine() -> &'static str {
    env!("CARGO_BIN_EXE_engine")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-diff-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("engine.toml"), "name = \"diff\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"
local t = 0
function update(dt) t = t + 1 end
function draw()
    if t % 2 == 0 then gfx.clear(1) else gfx.clear(2) end
end
"#,
    )
    .unwrap();
    dir
}

fn screenshot(dir: &std::path::Path, frames: &str, out: &str) {
    let result = Command::new(engine())
        .args(["screenshot", "--frames", frames, "--out", out])
        .current_dir(dir)
        .output()
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn row(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .last()
        .unwrap_or_default()
        .split(',')
        .map(|part| part.trim().to_string())
        .collect()
}

#[test]
fn diff_reports_bbox_and_writes_visual() {
    let dir = scratch("changed");
    screenshot(&dir, "1", "a.png");
    screenshot(&dir, "2", "b.png");
    let out = Command::new(engine())
        .args(["diff", "a.png", "b.png", "--out", "out/diff.png"])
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
    assert!(stdout.contains("diff[1]{width,height,changed,total,percent,bbox}"));
    let fields = row(&stdout);
    assert!(fields.len() >= 6);
    assert_ne!(fields[2], "0", "deve haver diferença: {stdout}");
    assert!(stdout.contains("0,0,320,180"), "bbox presente: {stdout}");

    let file = std::fs::File::open(dir.join("out/diff.png")).unwrap();
    let reader = png::Decoder::new(BufReader::new(file)).read_info().unwrap();
    assert_eq!((reader.info().width, reader.info().height), (320, 180));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn equal_images_have_zero_diff() {
    let dir = scratch("equal");
    screenshot(&dir, "1", "a.png");
    let out = Command::new(engine())
        .args(["diff", "a.png", "a.png"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let fields = row(&String::from_utf8_lossy(&out.stdout));
    assert_eq!(fields[2], "0");
    assert_eq!(fields[4], "0.00");
    assert_eq!(fields[5], "-");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn different_dimensions_fail_with_e111() {
    let dir = scratch("size");
    screenshot(&dir, "1", "a.png");
    let tiny = dir.join("tiny.png");
    let file = std::fs::File::create(&tiny).unwrap();
    let mut encoder = png::Encoder::new(file, 1, 1);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&[0, 0, 0])
        .unwrap();

    let out = Command::new(engine())
        .args(["diff", "a.png", "tiny.png"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("E111"));
    std::fs::remove_dir_all(&dir).ok();
}
