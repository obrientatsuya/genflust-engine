//! GPUI window bootstrap: display-fitted bounds and the single-window run
//! loop shared by sprite, VFX, scene and live editor shells.
use api::EngineError;

/// Window bounds that fit the current display's logical work area.
#[cfg(feature = "gpui")]
pub(crate) fn fitted_bounds(
    cx: &mut gpui::App,
    width: f32,
    height: f32,
) -> gpui::Bounds<gpui::Pixels> {
    use gpui::{Bounds, px, size};

    let mut w = width;
    let mut h = height;
    if let Some(display) = cx.primary_display() {
        let bounds = display.bounds();
        let avail_w = f32::from(bounds.size.width);
        let avail_h = f32::from(bounds.size.height);
        if avail_w > 0.0 {
            w = w.min((avail_w - 24.0).max(960.0));
        }
        if avail_h > 0.0 {
            h = h.min((avail_h - 64.0).max(540.0));
        }
    }
    Bounds::centered(None, size(px(w), px(h)), cx)
}

#[cfg(feature = "gpui")]
pub(crate) fn open_editor_window<V: gpui::Render + 'static>(
    title: &str,
    width: f32,
    height: f32,
    build: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> gpui::Entity<V> + 'static,
) -> Result<(), EngineError> {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{App, Application, TitlebarOptions, WindowBounds, WindowOptions};
    let title: gpui::SharedString = title.to_string().into();

    let outcome: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let outcome_window = outcome.clone();
    Application::new().run(move |cx: &mut App| {
        // Register the RPG Awesome pack before any window opens; a failure is
        // explicit (R18), never a silent fallback.
        let font = cx.text_system().add_fonts(vec![std::borrow::Cow::Borrowed(
            crate::design_icons::ICON_FONT_BYTES,
        )]);
        if let Err(err) = font {
            *outcome_window.borrow_mut() = Some(format!("icon font registration failed: {err}"));
            cx.quit();
            return;
        }
        let bounds = fitted_bounds(cx, width, height);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(title.clone()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                // Brand icon (owner ICO): WM_SETICON on Windows; no-op elsewhere.
                let _ = crate::design_brand::apply_window_icon(window);
                build(window, cx)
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
            format!("could not open editor window: {err}"),
            "check the graphical session or run engine check/screenshot headless",
        ));
    }
    Ok(())
}
