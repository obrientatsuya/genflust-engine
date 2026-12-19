//! Phase 9 end-to-end flow (09-07): visual-style scene edits saved from the
//! shared SceneDoc model run through pure CLI check/cycle/build; a small
//! sample extension can be added and removed without breaking Bomberman.
mod common;

use std::collections::BTreeMap;
use std::path::Path;

use common::{bomberman, run_engine, scratch};
use editor_core::SceneDoc;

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

#[test]
fn visual_scene_edits_flow_through_cli_cycle_and_build_without_gui() {
    let dir = scratch("p9-flow");
    copy_dir(&bomberman(), &dir);
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    doc.set_field("enemy1", "props", "speed", "2").unwrap();
    doc.insert_entity("phase9_marker", "empty", None).unwrap();
    doc.set_reference("phase9_marker", "owner", Some("player"))
        .unwrap();
    doc.add_message("game", "ping", "player", BTreeMap::new())
        .unwrap();
    doc.save().unwrap();
    let saved = std::fs::read_to_string(dir.join("scenes/level1.toml")).unwrap();
    assert!(saved.contains("speed = 2"), "{saved}");
    assert!(saved.contains("phase9_marker") && saved.contains("[entities.references]"));
    assert!(saved.contains("[[entities.messages]]"));
    // Reopen through the same validator used by CLI/editor.
    let reopened = SceneDoc::open(&dir).unwrap().unwrap();
    assert_eq!(
        reopened
            .entity("phase9_marker")
            .unwrap()
            .references
            .get("owner")
            .map(String::as_str),
        Some("player")
    );
    // CLI-only verification flow: check -> cycle -> build.
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    let cycle = run_engine(&dir, &["cycle"]);
    assert_eq!(cycle.status.code(), Some(0), "{}", output(&cycle));
    assert!(output(&cycle).contains("cycle: ok"));
    let build = run_engine(&dir, &["build"]);
    assert_eq!(build.status.code(), Some(0), "{}", output(&build));
    assert!(output(&build).contains("build: ok"));
    assert!(dir.join("out/build/manifest.toon").is_file());
    // Invalid edit flags fail before any UI opens, with or without the
    // `editor` feature.
    let bad_edit = run_engine(&dir, &["edit", "scene", "level1", "--size", "16x16"]);
    assert_eq!(bad_edit.status.code(), Some(1), "{}", output(&bad_edit));
    assert!(output(&bad_edit).contains("E110"), "{}", output(&bad_edit));
    // Opening the visual editor without the `editor` feature is a structured
    // E150 with the exact cargo command; editing/validating never needs a GUI.
    #[cfg(not(feature = "editor"))]
    {
        let edit = run_engine(&dir, &["edit", "scene", "level1"]);
        assert_eq!(edit.status.code(), Some(1), "{}", output(&edit));
        assert!(output(&edit).contains("E150"), "{}", output(&edit));
    }

    // Remove core does not need the editor to compile/run the edited project.
    let scene_file = dir.join("scenes/level1.toml");
    let scene_text = std::fs::read_to_string(&scene_file).unwrap();
    assert!(scene_text.contains("phase9_marker"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn sample_data_inspector_extension_is_added_and_removed_without_breaking_project() {
    let dir = scratch("p9-extension");
    copy_dir(&bomberman(), &dir);
    let plugin_src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("plugins")
        .join("data_inspector");
    copy_dir(&plugin_src, &dir.join("plugins/data_inspector"));
    let toml = std::fs::read_to_string(dir.join("engine.toml")).unwrap();
    std::fs::write(
        dir.join("engine.toml"),
        format!("{toml}\n[plugins]\nenabled = [\"data_inspector\"]\n"),
    )
    .unwrap();
    let out = run_engine(&dir, &["live", "--frames", "1", "--out", "out/p9-live.png"]);
    assert_eq!(out.status.code(), Some(0), "{}", output(&out));
    assert!(
        output(&out).contains("game_data") || output(&out).contains("Game data"),
        "extension panel discovered: {}",
        output(&out)
    );
    // Removing the extension (folder + config entry) keeps the project valid.
    std::fs::remove_dir_all(dir.join("plugins/data_inspector")).unwrap();
    let toml = std::fs::read_to_string(dir.join("engine.toml")).unwrap();
    std::fs::write(
        dir.join("engine.toml"),
        toml.replace("enabled = [\"data_inspector\"]", "enabled = []"),
    )
    .unwrap();
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    let cycle = run_engine(&dir, &["cycle"]);
    assert_eq!(cycle.status.code(), Some(0), "{}", output(&cycle));
    let live = run_engine(
        &dir,
        &["live", "--frames", "1", "--out", "out/p9-live2.png"],
    );
    assert_eq!(live.status.code(), Some(0), "{}", output(&live));
    assert!(!output(&live).contains("game_data"));
    std::fs::remove_dir_all(&dir).ok();
}
