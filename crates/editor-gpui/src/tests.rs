use super::*;

#[test]
fn open_state_reports_missing_project_before_ui() {
    let dir = std::env::temp_dir().join(format!("genflust-editor-gpui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let err = open_state(&dir, "player").unwrap_err();
    assert_eq!(err.code, "E151");
    assert!(err.msg.contains("engine.toml"));
}

#[test]
fn open_scene_state_validates_before_ui() {
    let dir = std::env::temp_dir().join(format!("genflust-editor-scene-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let err = match open_scene_state(&dir, "level1") {
        Ok(_) => panic!("missing project cannot open scene document"),
        Err(err) => err,
    };
    assert_eq!(err.code, "E153");
    assert!(err.msg.contains("scenes/level1.toml"));
}

#[test]
fn open_vfx_state_validates_before_ui() {
    let dir = std::env::temp_dir().join(format!("genflust-editor-vfx-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let err = match open_vfx_state(&dir, "explosion") {
        Ok(_) => panic!("missing project cannot open VFX session"),
        Err(err) => err,
    };
    assert_eq!(err.code, "E151");
    assert!(err.msg.contains("engine.toml"));
}
