//! Phase 10 package tests: deterministic `.pak`, clean packaged runtime
//! (tests/replay/hash parity), lazy loading, version/module rejection and
//! examples/kits/VFX packaged coverage.
mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use app::Project;
use common::{engine, run_engine, scratch, write};

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap().flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            if from.file_name().and_then(|n| n.to_str()) != Some("out") {
                copy_dir(&from, &to);
            }
        } else {
            std::fs::copy(&from, &to).unwrap();
        }
    }
}

fn output(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn exe_name() -> &'static str {
    Path::new(engine())
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap()
}

/// Copies the packaged files and the engine binary to a clean scratch dir.
fn clean_install(project: &Path, name: &str) -> PathBuf {
    let clean = scratch(name);
    let manifest = std::fs::read_to_string(project.join("out/build/manifest.toon")).unwrap();
    let pkg_rel = manifest
        .lines()
        .find_map(|l| l.trim().strip_prefix("package_dir: "))
        .unwrap_or_default()
        .trim()
        .to_string();
    let pkg = project.join(&pkg_rel);
    for entry in std::fs::read_dir(&pkg).unwrap().flatten() {
        std::fs::copy(entry.path(), clean.join(entry.file_name())).unwrap();
    }
    std::fs::copy(engine(), clean.join(exe_name())).unwrap();
    clean
}

fn run_clean(clean: &Path, args: &[&str]) -> std::process::Output {
    Command::new(clean.join(exe_name()))
        .args(args)
        .current_dir(clean)
        .output()
        .unwrap()
}

#[test]
fn build_pak_is_deterministic_clean_install_matches_hash_and_lazy_loads() {
    let dir = scratch("p10-hello");
    copy_dir(&common::hello(), &dir);
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::copy(
        common::hello()
            .parent()
            .unwrap()
            .join("tileset/assets/tiles.png"),
        dir.join("assets/player_idle.png"),
    )
    .unwrap();
    let first = run_engine(&dir, &["build", "--target", "linux", "--profile", "dev"]);
    assert_eq!(first.status.code(), Some(0), "{}", output(&first));
    let pak_path = dir.join("out/build/hello/game.pak");
    let first_bytes = std::fs::read(&pak_path).unwrap();
    let manifest = std::fs::read_to_string(dir.join("out/build/manifest.toon")).unwrap();
    assert!(manifest.contains("target: linux"), "{manifest}");
    assert!(manifest.contains("profile: dev"), "{manifest}");
    assert!(manifest.contains("pak_hash:"), "{manifest}");
    // Same sources = identical determinism/bytes.
    let second = run_engine(&dir, &["build", "--target", "linux", "--profile", "dev"]);
    assert_eq!(second.status.code(), Some(0), "{}", output(&second));
    assert_eq!(first_bytes, std::fs::read(&pak_path).unwrap());
    // Invalid target/profile diagnostics are E177.
    for bad in [
        run_engine(&dir, &["build", "--target", "macos"]),
        run_engine(&dir, &["build", "--profile", "fast"]),
    ] {
        assert_eq!(bad.status.code(), Some(1), "{}", output(&bad));
        assert!(output(&bad).contains("E177"), "{}", output(&bad));
    }

    let pak = pak::Pak::open(&pak_path).unwrap();
    assert_eq!(pak.backing(), pak::Backing::Mapped);
    let names = pak.names();
    assert!(names.contains(&"main.luau"));
    assert!(names.contains(&"assets.bin"));
    assert!(names.contains(&"atlas.bin"));
    assert!(names.contains(&"palette.bin"));
    assert!(names.contains(&"pak.toml"));
    assert!(
        names
            .iter()
            .all(|n| !n.ends_with(".png") && !n.ends_with(".luau.toml")),
        "raw sources must not be shipped: {names:?}"
    );
    assert_eq!(
        pak.info("main.luau").unwrap().kind,
        pak::EntryKind::Bytecode
    );
    let original = std::fs::read_to_string(dir.join("main.luau")).unwrap();
    assert_ne!(&*pak.entry("main.luau").unwrap(), original.as_bytes());

    // Clean install outside the workspace: source/package deterministic hash parity.
    let clean = clean_install(&dir, "p10-hello-clean");
    let mut source = Project::build(&dir, 42).unwrap();
    source.run_frames(10).unwrap();
    let mut packaged = Project::build(&clean, 42).unwrap();
    assert_eq!(packaged.pak_backing(), Some("mmap"));
    let before: Vec<String> = packaged.pak_loaded_names();
    assert!(
        !before.iter().any(|n| n == "atlas.bin"),
        "atlas starts lazy"
    );
    assert!(before.iter().any(|n| n == "main.luau"));
    packaged.run_frames(10).unwrap();
    assert_eq!(packaged.frame_hash, source.frame_hash);
    let loaded = packaged.pak_loaded_names();
    assert!(
        loaded.iter().any(|n| n == "atlas.bin"),
        "first sprite use loads atlas"
    );
    assert!(packaged.pak_stats().unwrap().bytes_loaded > 0);

    let run = run_clean(&clean, &["run", "--frames", "2"]);
    assert_eq!(run.status.code(), Some(0), "{}", output(&run));
    let test = run_clean(&clean, &["test"]);
    assert_eq!(test.status.code(), Some(0), "{}", output(&test));
    let record = run_clean(
        &clean,
        &["run", "--frames", "20", "--record", "--out", "out/in.toon"],
    );
    assert_eq!(record.status.code(), Some(0), "{}", output(&record));
    let mut expected = Project::build(&clean, 42).unwrap();
    expected.run_frames(20).unwrap();
    let replay = run_clean(&clean, &["replay", "out/in.toon"]);
    assert_eq!(replay.status.code(), Some(0), "{}", output(&replay));
    assert!(
        output(&replay).contains(&format!("{:016x}", expected.frame_hash)),
        "{}",
        output(&replay)
    );

    // Bytecode/VM version mismatch is rejected with E176.
    let mut builder = pak::PakBuilder::new();
    for entry in pak.entries() {
        let mut bytes = pak.entry(&entry.name).unwrap().to_vec();
        if entry.name == "pak.toml" {
            let text = String::from_utf8(bytes).unwrap();
            let start = text.find("luau_version = \"").unwrap() + "luau_version = \"".len();
            let end = start + text[start..].find('"').unwrap();
            bytes = format!("{}Luau 0{}", &text[..start], &text[end..]).into_bytes();
        }
        builder.add(entry.kind, &entry.name, bytes).unwrap();
    }
    let bad_clean = scratch("p10-bad-version");
    std::fs::write(bad_clean.join("game.pak"), builder.build().unwrap()).unwrap();
    std::fs::copy(engine(), bad_clean.join(exe_name())).unwrap();
    let bad = run_clean(&bad_clean, &["run", "--frames", "1"]);
    assert_eq!(bad.status.code(), Some(1), "{}", output(&bad));
    assert!(output(&bad).contains("E176"), "{}", output(&bad));
    for d in [dir, clean, bad_clean] {
        std::fs::remove_dir_all(d).ok();
    }
}

#[test]
fn bomberman_package_tests_replay_plugins_and_rejects_absent_modules() {
    let dir = scratch("p10-bomb");
    copy_dir(&common::bomberman(), &dir);
    // Disabled plugin source is not packaged (modules disabled by config).
    let plugin_src =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/plugins/data_inspector");
    copy_dir(&plugin_src, &dir.join("plugins/data_inspector"));
    let built = run_engine(&dir, &["build"]);
    assert_eq!(built.status.code(), Some(0), "{}", output(&built));
    let pak_path = dir.join("out/build/bomberman/game.pak");
    let pak = pak::Pak::open(&pak_path).unwrap();
    assert!(
        pak.names().iter().all(|n| !n.starts_with("plugins/")),
        "disabled plugin must not be shipped: {:?}",
        pak.names()
    );
    let meta_bytes = pak.entry("pak.toml").unwrap();
    let meta = std::str::from_utf8(&meta_bytes).unwrap();
    assert!(meta.contains("features = []"), "{meta}");

    let clean = clean_install(&dir, "p10-bomb-clean");
    let mut source = Project::build(&dir, 42).unwrap();
    source.run_frames(12).unwrap();
    let mut packaged = Project::build(&clean, 42).unwrap();
    packaged.run_frames(12).unwrap();
    assert_eq!(packaged.frame_hash, source.frame_hash);
    let test = run_clean(&clean, &["test"]);
    assert_eq!(test.status.code(), Some(0), "{}", output(&test));
    let record = run_clean(
        &clean,
        &["run", "--frames", "16", "--record", "--out", "out/r.toon"],
    );
    assert_eq!(record.status.code(), Some(0), "{}", output(&record));
    let replay = run_clean(&clean, &["replay", "out/r.toon"]);
    assert_eq!(replay.status.code(), Some(0), "{}", output(&replay));
    let cycle = run_clean(&clean, &["cycle", "--frames", "5"]);
    assert_eq!(cycle.status.code(), Some(0), "{}", output(&cycle));
    assert!(output(&cycle).contains("cycle: ok"));
    drop(pak);

    // Enabling the plugin makes it part of the pak and loadable in clean install.
    let toml = std::fs::read_to_string(dir.join("engine.toml")).unwrap();
    std::fs::write(
        dir.join("engine.toml"),
        format!("{toml}\n[plugins]\nenabled = [\"data_inspector\"]\n"),
    )
    .unwrap();
    let built = run_engine(&dir, &["build"]);
    assert_eq!(built.status.code(), Some(0), "{}", output(&built));
    let pak = pak::Pak::open(&pak_path).unwrap();
    assert!(pak.contains("plugins/data_inspector/plugin.toml"));
    assert!(pak.contains("plugins/data_inspector/init.luau"));
    let clean_enabled = clean_install(&dir, "p10-bomb-plugin");
    let packaged = Project::build(&clean_enabled, 42).unwrap();
    assert_eq!(packaged.loaded_plugins(), &["data_inspector".to_string()]);
    let run = run_clean(&clean_enabled, &["run", "--frames", "3"]);
    assert_eq!(run.status.code(), Some(0), "{}", output(&run));

    // Runtime rejects a pak whose declared capability is absent from the build.
    let mut builder = pak::PakBuilder::new();
    for entry in pak.entries() {
        let mut bytes = pak.entry(&entry.name).unwrap().to_vec();
        if entry.name == "engine.toml" {
            let text = String::from_utf8(bytes).unwrap();
            bytes = format!("features = [\"juice\"]\n{text}").into_bytes();
        }
        builder.add(entry.kind, &entry.name, bytes).unwrap();
    }
    let bad = scratch("p10-absent-module");
    std::fs::write(bad.join("game.pak"), builder.build().unwrap()).unwrap();
    std::fs::copy(engine(), bad.join(exe_name())).unwrap();
    let run = run_clean(&bad, &["run", "--frames", "1"]);
    assert_eq!(run.status.code(), Some(1), "{}", output(&run));
    assert!(output(&run).contains("E025"), "{}", output(&run));
    for d in [dir, clean, clean_enabled, bad] {
        std::fs::remove_dir_all(d).ok();
    }
}

#[test]
fn tileset_kits_and_vfx_package_roundtrip() {
    // Tilemap example: baked map sprite lives in the atlas and draws identically.
    let tile = scratch("p10-tileset");
    copy_dir(&common::hello().parent().unwrap().join("tileset"), &tile);
    let built = run_engine(&tile, &["build"]);
    assert_eq!(built.status.code(), Some(0), "{}", output(&built));
    let clean = clean_install(&tile, "p10-tileset-clean");
    let mut src = Project::build(&tile, 42).unwrap();
    src.run_frames(6).unwrap();
    let mut pkg = Project::build(&clean, 42).unwrap();
    pkg.run_frames(6).unwrap();
    assert_eq!(pkg.frame_hash, src.frame_hash);

    // Generated kit template: new -> build -> clean package run.
    let kit = scratch("p10-kit");
    let new = run_engine(&kit, &["new", "demo", "--template", "platformer"]);
    assert_eq!(new.status.code(), Some(0), "{}", output(&new));
    let demo = kit.join("demo");
    let built = run_engine(&demo, &["build"]);
    assert_eq!(built.status.code(), Some(0), "{}", output(&built));
    let clean_demo = clean_install(&demo, "p10-kit-clean");
    let run = run_clean(&clean_demo, &["run", "--frames", "5"]);
    assert_eq!(run.status.code(), Some(0), "{}", output(&run));
    let test = run_clean(&clean_demo, &["test"]);
    assert_eq!(test.status.code(), Some(0), "{}", output(&test));

    // VFX project: effect TOML shipped only when juice capability is declared.
    let vfx = scratch("p10-vfx");
    write(
        &vfx,
        "engine.toml",
        "name = \"vfx\"\nfeatures = [\"juice\"]\n",
    );
    write(
        &vfx,
        "main.luau",
        "--!strict\nlocal t = 0\nfunction load() end\nfunction update(dt: number)\n  t = t + 1\n  if t == 2 then juice.fx(\"explosion\", 40, 20) end\nend\nfunction draw() gfx.clear(0) end\n",
    );
    std::fs::create_dir_all(vfx.join("vfx")).unwrap();
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/vfx/explosion.toml"),
        vfx.join("vfx/explosion.toml"),
    )
    .unwrap();
    let built = run_engine(&vfx, &["build"]);
    assert_eq!(built.status.code(), Some(0), "{}", output(&built));
    let pak = pak::Pak::open(&vfx.join("out/build/vfx/game.pak")).unwrap();
    assert!(pak.contains("vfx/explosion.toml"));
    let clean_vfx = clean_install(&vfx, "p10-vfx-clean");
    let mut src = Project::build(&vfx, 42).unwrap();
    src.run_frames(8).unwrap();
    let mut pkg = Project::build(&clean_vfx, 42).unwrap();
    pkg.run_frames(8).unwrap();
    assert_eq!(pkg.frame_hash, src.frame_hash);
    for d in [tile, clean, kit, clean_demo, vfx, clean_vfx] {
        std::fs::remove_dir_all(d).ok();
    }
}
