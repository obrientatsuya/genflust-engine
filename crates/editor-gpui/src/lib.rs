//! Shell GPUI do editor (ENGINE_VISION2 Â§6.4 / ENG-07/08): editor de sprites e
//! editor de VFX atrÃ¡s da feature `editor` do binÃ¡rio; runtime do jogo nÃ£o
//! depende deste crate. Toda a UI usa o design system RCD/Linear/Zed em
//! `design.rs`.

#[cfg(feature = "gpui")]
mod canvas_fit;
#[cfg(feature = "gpui")]
mod canvas_paint;
#[cfg(feature = "gpui")]
mod canvas_view;
#[cfg(feature = "gpui")]
mod design;
#[cfg(feature = "gpui")]
mod design_shell;
#[cfg(feature = "gpui")]
mod design_widgets;
#[cfg(feature = "gpui")]
mod edit_frames;
#[cfg(feature = "gpui")]
mod edit_view;
#[cfg(feature = "gpui")]
mod frame_clock;
#[cfg(feature = "gpui")]
mod inspector;
#[cfg(feature = "gpui")]
mod live_canvas;
#[cfg(feature = "gpui")]
mod live_chrome;
#[cfg(feature = "gpui")]
mod live_edit;
#[cfg(feature = "gpui")]
mod live_feed;
#[cfg(feature = "gpui")]
mod live_feed_row;
#[cfg(feature = "gpui")]
mod live_field;
#[cfg(feature = "gpui")]
mod live_open;
#[cfg(feature = "gpui")]
mod live_scene;
#[cfg(feature = "gpui")]
mod live_state;
#[cfg(feature = "gpui")]
mod live_timeline;
#[cfg(feature = "gpui")]
mod live_view;
#[cfg(feature = "gpui")]
mod scene_chrome;
#[cfg(feature = "gpui")]
mod scene_inspector;
#[cfg(feature = "gpui")]
mod scene_inspector_components;
#[cfg(feature = "gpui")]
mod scene_inspector_relations;
#[cfg(feature = "gpui")]
mod scene_pending;
#[cfg(feature = "gpui")]
mod scene_rail;
#[cfg(feature = "gpui")]
mod scene_stage;
#[cfg(feature = "gpui")]
mod scene_view;
#[cfg(feature = "gpui")]
mod sprite_animations;
#[cfg(feature = "gpui")]
mod sprite_chrome;
#[cfg(feature = "gpui")]
mod sprite_frames;
#[cfg(feature = "gpui")]
mod sprite_input;
#[cfg(feature = "gpui")]
mod sprite_palette;
#[cfg(feature = "gpui")]
mod sprite_preview;
#[cfg(feature = "gpui")]
mod sprite_setup;
#[cfg(feature = "gpui")]
mod sprite_setup_controls;
#[cfg(feature = "gpui")]
mod sprite_widgets;
#[cfg(feature = "gpui")]
mod vfx_chrome;
#[cfg(feature = "gpui")]
mod vfx_emitter_form;
#[cfg(feature = "gpui")]
mod vfx_emitter_limits;
#[cfg(feature = "gpui")]
mod vfx_gradient;
#[cfg(feature = "gpui")]
mod vfx_inspector;
#[cfg(feature = "gpui")]
mod vfx_inspector_extra;
#[cfg(feature = "gpui")]
mod vfx_metrics;
#[cfg(feature = "gpui")]
mod vfx_preview;
#[cfg(feature = "gpui")]
mod vfx_sidebar;
#[cfg(feature = "gpui")]
mod vfx_view;
#[cfg(feature = "gpui")]
mod vfx_widgets;
#[cfg(feature = "gpui")]
mod view;
#[cfg(feature = "gpui")]
mod window;
#[cfg(feature = "gpui")]
use window::{fitted_bounds, open_editor_window};
#[cfg(feature = "gpui")]
mod workspace_view;

#[cfg(feature = "gpui")]
pub use scene_view::SceneView;
#[cfg(feature = "gpui")]
pub use vfx_view::VfxView;
#[cfg(feature = "gpui")]
pub use view::EditorView;

pub mod live_backend;

use std::path::Path;

use api::EngineError;
use editor_core::{ShellState, VfxSession};

/// Valida e abre o shell de sprite jÃ¡ no asset pedido.
pub fn open_state(root: &Path, sprite: &str) -> Result<ShellState, EngineError> {
    ShellState::open(root, sprite)
}

/// Headless sprite creation (`engine edit sprite <name> --size WxH`).
pub fn create_sprite(
    root: &Path,
    name: &str,
    width: u32,
    height: u32,
    frames: u32,
) -> Result<(), EngineError> {
    let mut session =
        editor_core::EditSession::create_blank_frames(root, name, width, height, frames)?;
    session.save()
}

/// Headless PSD/PNG import (`engine edit sprite <name> --import file [--frames N]`).
pub fn import_sprite(
    root: &Path,
    name: &str,
    source: &Path,
    frames: u32,
) -> Result<editor_core::ImportSummary, EngineError> {
    let (mut session, summary) =
        editor_core::EditSession::create_imported_frames(root, name, source, frames)?;
    session.save()?;
    Ok(summary)
}

/// Valida e abre o shell de VFX no efeito existente (diagnÃ³stico antes da UI).
pub fn open_vfx_state(root: &Path, name: &str) -> Result<VfxSession, EngineError> {
    VfxSession::open_existing(root, name)
}

/// Abre a janela GPUI do editor de sprites e bloqueia atÃ© fechar.
#[cfg(feature = "gpui")]
pub fn run_shell(root: &Path, sprite: &str) -> Result<(), EngineError> {
    let state = open_state(root, sprite)?;
    run_state(state)
}

#[cfg(not(feature = "gpui"))]
pub fn run_shell(root: &Path, sprite: &str) -> Result<(), EngineError> {
    let _ = (root, sprite);
    Err(EngineError::new(
        "E150",
        "editor-gpui compiled without GPUI (feature gpui)",
        "enable the editor feature of the binary: cargo run -p app --features editor -- edit sprite <name>",
    ))
}

/// Abre a janela GPUI do editor de VFX e bloqueia atÃ© fechar.
#[cfg(feature = "gpui")]
pub fn run_vfx_shell(root: &Path, name: &str) -> Result<(), EngineError> {
    let session = open_vfx_state(root, name)?;
    run_vfx_state(session, root)
}

#[cfg(not(feature = "gpui"))]
pub fn run_vfx_shell(root: &Path, name: &str) -> Result<(), EngineError> {
    let _ = (root, name);
    Err(EngineError::new(
        "E150",
        "editor-gpui compiled without GPUI (feature gpui)",
        "enable the editor feature of the binary: cargo run -p app --features editor -- edit vfx <name>",
    ))
}

/// Roda o shell de sprites com estado jÃ¡ validado.
#[cfg(feature = "gpui")]
pub fn run_state(state: ShellState) -> Result<(), EngineError> {
    use gpui::AppContext as _;
    let mut state = Some(state);
    open_editor_window(design::WINDOW_W, design::WINDOW_H, move |window, cx| {
        let state = state.take().expect("single sprite shell");
        cx.new(|cx| EditorView::new(state, window, cx))
    })
}

/// Roda o shell de VFX com estado jÃ¡ validado.
#[cfg(feature = "gpui")]
pub fn run_vfx_state(session: VfxSession, root: &Path) -> Result<(), EngineError> {
    use gpui::AppContext as _;
    let root = root.to_path_buf();
    let mut session = Some(session);
    open_editor_window(design::WINDOW_W, design::WINDOW_H, move |window, cx| {
        let session = session.take().expect("single vfx shell");
        cx.new(|cx| VfxView::new(session, &root, window, cx))
    })
}

/// Valida e abre a cena textual `<name>.toml` (ou caminho relativo) no editor.
pub fn open_scene_state(root: &Path, name: &str) -> Result<editor_core::SceneDoc, EngineError> {
    let rel = if name.ends_with(".toml") || name.contains('/') || name.contains('\\') {
        name.to_string()
    } else {
        format!("scenes/{name}.toml")
    };
    editor_core::SceneDoc::open_rel(root, &rel)
}

/// Abre a janela GPUI do editor de cenas e bloqueia atÃ© fechar.
#[cfg(feature = "gpui")]
pub fn run_scene_shell(root: &Path, name: &str) -> Result<(), EngineError> {
    let doc = open_scene_state(root, name)?;
    run_scene_state(doc, root)
}

#[cfg(not(feature = "gpui"))]
pub fn run_scene_shell(root: &Path, name: &str) -> Result<(), EngineError> {
    let _ = (root, name);
    Err(EngineError::new(
        "E150",
        "editor-gpui compiled without GPUI (feature gpui)",
        "enable the editor feature of the binary: cargo run -p app --features editor -- edit scene <name>",
    ))
}

/// Roda o shell de cenas com documento jÃ¡ validado.
#[cfg(feature = "gpui")]
pub fn run_scene_state(doc: editor_core::SceneDoc, root: &Path) -> Result<(), EngineError> {
    use gpui::AppContext as _;
    let root = root.to_path_buf();
    let mut doc = Some(doc);
    open_editor_window(design::WINDOW_W, design::WINDOW_H, move |window, cx| {
        let doc = doc.take().expect("single scene shell");
        cx.new(|cx| SceneView::new(doc, &root, window, cx))
    })
}
#[cfg(test)]
mod tests {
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
        let dir =
            std::env::temp_dir().join(format!("genflust-editor-scene-{}", std::process::id()));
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
}
