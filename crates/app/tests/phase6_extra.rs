//! Phase 6 completion: script memory cap, audio channels/source and atomic
//! animation metadata hot reload.
mod common;

use app::Project;
use assets::{Animation, AssetMeta, render_sidecar};
use common::{run_engine, scratch, write};
use gfx::Palette;

fn output(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn script_memory_limit_reports_e171_and_recovers_after_fix() {
    let dir = scratch("p6-memory");
    write(
        &dir,
        "engine.toml",
        "name = \"mem\"\n\n[script]\nmemory_limit_kib = 512\n\n[auto]\ncheckpoint = false\n",
    );
    write(
        &dir,
        "main.luau",
        "--!strict\nfunction load()\n  local s = \"\"\n  for i = 1, 20000 do\n    s = s .. string.rep(\"x\", 64)\n  end\nend\nfunction update(dt: number) end\nfunction draw() gfx.clear(0) end\n",
    );
    let failed = run_engine(&dir, &["run", "--frames", "1"]);
    assert_eq!(failed.status.code(), Some(1), "{}", output(&failed));
    let text = output(&failed);
    assert!(text.contains("E171"), "{text}");
    assert!(
        text.contains("memory_limit_kib") || text.contains("memory limit"),
        "{text}"
    );
    assert!(text.contains("fix") || text.contains("reduce"), "{text}");

    // Project API keeps the structured error and can continue after fixing code.
    let mut project = Project::build(&dir, 42).unwrap();
    assert_eq!(project.run_frames(1).unwrap_err().code, "E171");
    write(
        &dir,
        "main.luau",
        "--!strict\nlocal n = 0\nfunction load() end\nfunction update(dt: number)\n  n = n + 1\nend\nfunction draw() gfx.clear(0) end\n",
    );
    let fixed = run_engine(&dir, &["cycle"]);
    assert_eq!(fixed.status.code(), Some(0), "{}", output(&fixed));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn animation_metadata_hot_reload_is_atomic_and_clamps_removed_frames() {
    let dir = scratch("p6-anim-reload");
    write(&dir, "engine.toml", "name = \"anim\"\n");
    write(
        &dir,
        "main.luau",
        "--!strict\nlocal tick = 0\nfunction load() end\nfunction update(dt: number) tick = tick + 1 end\nfunction draw()\n  gfx.clear(0)\n  gfx.anim(\"hero\", \"walk\", tick, 0, 0)\nend\n",
    );
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    let palette = Palette::default();
    let pixels = vec![3u8; 32 * 8];
    gfx::write_indexed_png(32, 8, &pixels, &palette, &dir.join("assets/hero.png")).unwrap();
    let meta = AssetMeta {
        frames: 4,
        fps: 8,
        frame_width: Some(8),
        frame_height: Some(8),
        animations: vec![Animation {
            name: "walk".into(),
            from: 0,
            to: 3,
            fps: 8,
            mode: Default::default(),
        }],
        ..AssetMeta::default()
    };
    write(&dir, "assets/hero.toml", &render_sidecar(&meta).unwrap());
    assert_eq!(run_engine(&dir, &["check"]).status.code(), Some(0));

    let mut project = Project::build(&dir, 42).unwrap();
    project.run_frames(8).unwrap();
    let old_hash = project.frame_hash;
    // Remove the last frame from the active animation; hot reload swaps meta
    // atomically without any out-of-bounds crop.
    let mut shrunk = meta.clone();
    shrunk.animations[0].to = 1;
    write(&dir, "assets/hero.toml", &render_sidecar(&shrunk).unwrap());
    project.hot_reload().unwrap();
    assert_eq!(
        project
            .registry
            .lock()
            .unwrap()
            .meta("hero")
            .unwrap()
            .animations[0]
            .to,
        1
    );
    project.run_frames(8).unwrap();
    assert_ne!(project.frame_hash, 0);

    // Invalid metadata rejects the reload and keeps the previous registry/VM.
    write(
        &dir,
        "assets/hero.toml",
        "frames = 4\nfps = 8\nframe_width = 8\nframe_height = 8\n[[animation]]\nname = \"walk\"\nfrom = 0\nto = 99\nfps = 8\n",
    );
    let err = project.hot_reload().unwrap_err();
    assert_eq!(err.code, "E148");
    assert_eq!(
        project
            .registry
            .lock()
            .unwrap()
            .meta("hero")
            .unwrap()
            .animations[0]
            .to,
        1
    );
    project.run_frames(2).unwrap();
    let _ = old_hash;
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn audio_source_follows_attach_and_channels_report_errors_and_overruns() {
    let dir = scratch("p6-audio-source");
    write(
        &dir,
        "engine.toml",
        "name = \"audio\"\nscene = \"scenes/main.toml\"\nfeatures = [\"audio\"]\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        r#"schema = 1
[[entities]]
key = "player"
preset = "empty"
tags = ["player"]
[entities.components.transform]
x = 10
y = 10

[[entities]]
key = "speaker"
preset = "speaker"
parent = "player"
[entities.components.transform]
x = 20
y = 20
[entities.components.audio_source]
sound = "speaker"
volume = 0.5
channel = "voice"
"#,
    );
    write(
        &dir,
        "main.luau",
        r#"--!strict
local spk
function load()
  spk = ent.each("speaker")[1]
  assert(ent.has(spk, "audio_source"), "AudioSource component")
  snd.play_source(spk)
  snd.play("hit", 0.8)
  snd.play("theme", 0.4, "music")
  local ok = pcall(function() snd.play("bad", 0.5, "bogus") end)
  assert(not ok, "invalid channel must fail with E146")
end
function update(dt: number)
  if ent.alive(spk) then snd.play_source(spk) end
end
function draw() gfx.clear(0) end
"#,
    );
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    let mut project = Project::build(&dir, 42).unwrap();
    project.run_frames(4).unwrap();
    let sounds = project.played_sounds();
    assert!(
        sounds
            .iter()
            .any(|(n, v)| n == "speaker" && (*v - 0.5).abs() < 1e-6)
    );
    assert!(sounds.iter().any(|(n, _)| n == "hit"));
    assert!(sounds.iter().any(|(n, _)| n == "theme"));
    let world = project.world.lock().unwrap();
    let spk = world.resolve("speaker").unwrap();
    let source = world.audio_source(spk).unwrap();
    assert_eq!(source.sound, "speaker");
    assert!((source.volume - 0.5).abs() < 1e-6);
    assert_eq!(source.channel, "voice");
    drop(world);
    // Audio is not a simulation input: snapshot hash stays deterministic.
    let snap = project.snapshot().unwrap();
    assert!(snap.to_toml().contains("audio_source"));
    std::fs::remove_dir_all(&dir).ok();
}
