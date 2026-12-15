//! Shell GPUI do editor de pixel art (ENGINE_VISION2 §6.4 / ENG-07-01).
//! A UI só lê `editor_core::ShellState` e despacha ações; o runtime do jogo
//! não depende deste crate. GPUI é opcional (`feature gpui`), ligado apenas
//! pela feature `editor` do binário `engine`.

#[cfg(feature = "gpui")]
mod canvas_paint;
#[cfg(feature = "gpui")]
mod canvas_view;
#[cfg(feature = "gpui")]
mod view;
#[cfg(feature = "gpui")]
mod workspace_view;

#[cfg(feature = "gpui")]
pub use view::EditorView;

use std::path::Path;

use api::EngineError;
use editor_core::ShellState;

/// Valida e abre o shell já no sprite pedido; erro de projeto/asset volta
/// antes de qualquer janela (diagnóstico estruturado).
pub fn open_state(root: &Path, sprite: &str) -> Result<ShellState, EngineError> {
    ShellState::open(root, sprite)
}

/// Abre a janela GPUI do editor e bloqueia até fechar.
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
        "editor-gpui compilado sem GPUI (feature gpui)",
        "habilite a feature editor do binário: cargo run -p app --features editor -- edit sprite <nome>",
    ))
}

/// Roda o shell com estado já validado; devolve erro se a janela não abrir.
#[cfg(feature = "gpui")]
pub fn run_state(state: ShellState) -> Result<(), EngineError> {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{App, AppContext as _, Application, Bounds, WindowBounds, WindowOptions, px, size};

    let outcome: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let outcome_window = outcome.clone();
    Application::new().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1040.), px(680.)), cx);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |window, cx| cx.new(|cx| EditorView::new(state, window, cx)),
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
            format!("não consegui abrir a janela do editor: {err}"),
            "verifique a sessão gráfica disponível ou rode engine check/screenshot no modo headless",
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
}
