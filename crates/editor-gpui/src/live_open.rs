//! Opens the GPUI Live View window (feature editor).
use std::path::Path;
use std::rc::Rc;

use api::EngineError;
use gpui::{App, Application, TitlebarOptions, WindowBounds, WindowOptions, prelude::*};

use super::live_backend::LiveBackend;
use super::live_view::LiveView;

pub(crate) fn run_window(
    backend: Box<dyn LiveBackend>,
    root: &Path,
    project_name: &str,
    calm: bool,
) -> Result<(), EngineError> {
    let root = root.to_path_buf();
    let project_name = project_name.to_string();
    let mut backend = Some(backend);
    let outcome: Rc<std::cell::RefCell<Option<String>>> = Rc::new(std::cell::RefCell::new(None));
    let outcome_window = outcome.clone();
    Application::new().run(move |cx: &mut App| {
        // Register the RPG Awesome pack before opening the Live View window.
        let font = cx.text_system().add_fonts(vec![std::borrow::Cow::Borrowed(
            crate::design_icons::ICON_FONT_BYTES,
        )]);
        if let Err(err) = font {
            *outcome_window.borrow_mut() = Some(format!("icon font registration failed: {err}"));
            cx.quit();
            return;
        }
        let bounds = crate::fitted_bounds(cx, super::design::WINDOW_W, super::design::WINDOW_H);
        let project_name = project_name.clone();
        let root = root.clone();
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Genflust: Live View".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let _ = crate::design_brand::apply_window_icon(window);
                let backend = backend.take().expect("single live view");
                cx.new(|cx| LiveView::new(backend, &root, &project_name, calm, window, cx))
            },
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
            format!("could not open Live View window: {err}"),
            "check the graphical session or run engine screenshot/cycle headless",
        ));
    }
    Ok(())
}
