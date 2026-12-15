//! Shell GPUI do editor (ENGINE_VISION2 §6.4 / ENG-07/08): editor de sprites e
//! editor de VFX atrás da feature `editor` do binário; runtime do jogo não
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
mod workspace_view;

#[cfg(feature = "gpui")]
pub use vfx_view::VfxView;
#[cfg(feature = "gpui")]
pub use view::EditorView;

pub mod live_backend;

use std::path::Path;

use api::EngineError;
use editor_core::{ShellState, VfxSession};

/// Valida e abre o shell de sprite já no asset pedido.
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

/// Valida e abre o shell de VFX no efeito existente (diagnóstico antes da UI).
pub fn open_vfx_state(root: &Path, name: &str) -> Result<VfxSession, EngineError> {
    VfxSession::open_existing(root, name)
}

/// Abre a janela GPUI do editor de sprites e bloqueia até fechar.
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

/// Abre a janela GPUI do editor de VFX e bloqueia até fechar.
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

/// Roda o shell de sprites com estado já validado.
#[cfg(feature = "gpui")]
pub fn run_state(state: ShellState) -> Result<(), EngineError> {
    use gpui::AppContext as _;
    let mut state = Some(state);
    open_editor_window(1504.0, 740.0, move |window, cx| {
        let state = state.take().expect("single sprite shell");
        cx.new(|cx| EditorView::new(state, window, cx))
    })
}

/// Roda o shell de VFX com estado já validado.
#[cfg(feature = "gpui")]
pub fn run_vfx_state(session: VfxSession, root: &Path) -> Result<(), EngineError> {
    use gpui::AppContext as _;
    let root = root.to_path_buf();
    let mut session = Some(session);
    open_editor_window(1504.0, 740.0, move |window, cx| {
        let session = session.take().expect("single vfx shell");
        cx.new(|cx| VfxView::new(session, &root, window, cx))
    })
}

#[cfg(feature = "gpui")]
fn open_editor_window<V: gpui::Render + 'static>(
    width: f32,
    height: f32,
    build: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> gpui::Entity<V> + 'static,
) -> Result<(), EngineError> {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{App, Application, Bounds, WindowBounds, WindowOptions, px, size};

    let outcome: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let outcome_window = outcome.clone();
    Application::new().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            build,
        );
        if let Err(err) = result {
            *outcome_window.borrow_mut() = Some(err.to_string());
            cx.quit();
        }
        cx.activate(true);
    });
    if let Some(err) = outcome.borrow_mut().take() {
        return Err(EngineError::new(
            "E150",
            format!("could not open editor window: {err}"),
            "check the graphical session or run engine check/screenshot headless",
        ));
    }
    Ok(())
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
