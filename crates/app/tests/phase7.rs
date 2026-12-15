//! ENG-07-01: comando `engine edit sprite`, diagnóstico antecipado e
//! isolamento da feature `editor` (default não carrega GPUI).

mod common;

use common::{project, run_engine, scratch};

fn out_text(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn edit_requires_action_and_asset_name() {
    let dir = scratch("edit-usage");
    project(&dir, "");
    let missing = run_engine(&dir, &["edit"]);
    assert_eq!(missing.status.code(), Some(2));
    let missing_name = run_engine(&dir, &["edit", "sprite"]);
    assert_eq!(missing_name.status.code(), Some(2));
    std::fs::remove_dir_all(&dir).ok();
}

#[cfg(not(feature = "editor"))]
#[test]
fn edit_without_feature_is_structured_error() {
    let dir = scratch("edit-no-feature");
    project(&dir, "");
    let sprite = run_engine(&dir, &["edit", "sprite", "player"]);
    assert_eq!(sprite.status.code(), Some(1));
    let text = out_text(&sprite);
    assert!(text.contains("E150"), "{text}");
    assert!(text.contains("--features editor"), "{text}");
    assert!(text.contains("fix"), "{text}");
    let vfx = run_engine(&dir, &["edit", "vfx", "explosion"]);
    assert_eq!(vfx.status.code(), Some(1));
    let vfx_text = out_text(&vfx);
    assert!(vfx_text.contains("E150"), "{vfx_text}");
    assert!(vfx_text.contains("--features editor"), "{vfx_text}");
    std::fs::remove_dir_all(&dir).ok();
}

#[cfg(feature = "editor")]
#[test]
fn edit_with_feature_validates_before_opening_window() {
    let dir = scratch("edit-feature");
    project(&dir, "");
    let missing = run_engine(&dir, &["edit", "sprite", "player"]);
    assert_eq!(missing.status.code(), Some(1));
    let text = out_text(&missing);
    assert!(text.contains("E151"), "{text}");
    assert!(text.contains("player"), "{text}");
    let vfx = run_engine(&dir, &["edit", "vfx", "explosion"]);
    assert_eq!(vfx.status.code(), Some(1));
    let vfx_text = out_text(&vfx);
    assert!(vfx_text.contains("E151"), "{vfx_text}");
    assert!(vfx_text.contains("explosion"), "{vfx_text}");
    std::fs::remove_dir_all(&dir).ok();
}
