//! Sprite editor window: flat warm-paper workbench (workspace / canvas /
//! inspector) sharing the minimalist monochrome design system.
use editor_core::{CanvasAction, ShellAction, ShellState};
use gpui::{
    Context, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    Render, Styled, Window, div, prelude::*, px, rgb,
};

use super::{design, edit_view, inspector, workspace_view};

pub struct EditorView {
    pub(super) shell: ShellState,
    pub(super) canvas_origin: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    pub(super) pan_drag: Option<(f64, f64)>,
    pub(super) command_open: bool,
    focus_handle: FocusHandle,
}

impl EditorView {
    pub fn new(shell: ShellState, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        Self {
            shell,
            canvas_origin: std::rc::Rc::new(std::cell::Cell::new((0.0, 0.0))),
            pan_drag: None,
            command_open: false,
            focus_handle,
        }
    }

    pub(super) fn run_action(&mut self, action: ShellAction) {
        if let Err(err) = self.shell.apply(action) {
            self.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
        }
    }

    pub(super) fn apply_canvas(&mut self, action: CanvasAction) {
        self.shell.apply_canvas(action);
    }

    fn handle_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.clone();
        let control = event.keystroke.modifiers.control;
        let shift = event.keystroke.modifiers.shift;
        if control && key == "k" {
            self.command_open = !self.command_open;
            cx.notify();
            return;
        }
        if self.command_open && key == "escape" {
            self.command_open = false;
            cx.notify();
            return;
        }
        if edit_view::handle_edit_key(&mut self.shell, &key, control, shift) {
            cx.notify();
            return;
        }
        if let Some(action) = self.shell.keymap.lookup(&key) {
            self.apply_canvas(action);
            cx.notify();
        }
    }

    fn center(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let doc = &self.shell.document;
        div()
            .id("sprite-center-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .min_w(px(0.))
            .p_6()
            .gap_4()
            .overflow_scroll()
            .bg(rgb(design::BG))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_end()
                    .justify_between()
                    .gap_4()
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_2xl()
                                    .font_family(design::font_serif())
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(design::TEXT))
                                    .child(doc.name.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(design::font_mono())
                                    .text_color(rgb(design::TEXT_MUTED))
                                    .child(format!(
                                        "{}x{}  |  {} layers  |  {} frames",
                                        doc.width,
                                        doc.height,
                                        self.shell.session.layer_count(),
                                        self.shell.session.frame_count()
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::TEXT_FAINT))
                            .child(doc.png_path.display().to_string()),
                    ),
            )
            .child(
                design::panel_card()
                    .flex_shrink_0()
                    .child(edit_view::edit_toolbar(&self.shell, cx))
                    .child(design::divider())
                    .child(self.canvas_area(cx)),
            )
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scale = window.scale_factor().max(1.0);
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width) / scale;
        let height = f32::from(viewport.height) / scale;
        div()
            .id("editor-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this: &mut Self, event: &KeyDownEvent, _, cx| {
                this.handle_key(event, cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this: &mut Self, _, window, _| {
                    window.focus(&this.focus_handle);
                }),
            )
            .flex()
            .flex_col()
            .w(px(width))
            .h(px(height))
            .overflow_hidden()
            .bg(rgb(design::BG))
            .font_family(design::font_ui())
            .text_color(rgb(design::TEXT))
            .child(self.header(cx))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h(px(0.))
                    .child(workspace_view::workspace_panel(&self.shell, cx))
                    .child(self.center(cx))
                    .child(inspector::inspector_panel(&self.shell, cx)),
            )
            .child(if self.command_open {
                div().child(self.command_menu(cx))
            } else {
                div()
            })
            .child(self.footer())
    }
}
