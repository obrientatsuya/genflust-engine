//! Sprite editor window: dense Linear-like chrome, Zed-like workbench
//! (workspace / canvas / inspector) and shared design tokens.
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
            .p_3()
            .gap_3()
            .overflow_y_scroll()
            .bg(rgb(design::BG))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(design::TEXT))
                                    .child(doc.name.clone()),
                            )
                            .child(design::badge(
                                self.shell.session.tool.label(),
                                design::ACCENT,
                            ))
                            .child(design::badge(
                                format!("{} layers", self.shell.session.layer_count()),
                                design::TEXT_MUTED,
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(design::TEXT_FAINT))
                            .child(doc.png_path.display().to_string()),
                    ),
            )
            .child(
                design::panel_card()
                    .child(design::section_header(
                        "Tools & palette",
                        Some("click or drag to paint".into()),
                    ))
                    .child(edit_view::edit_toolbar(&self.shell, cx)),
            )
            .child(
                design::panel_card()
                    .child(design::section_header(
                        "Pixel-perfect canvas",
                        Some("true zoom 1..64 · grid overlay · 1x preview".into()),
                    ))
                    .child(self.canvas_area(cx)),
            )
    }
}

impl Render for EditorView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .size_full()
            .bg(rgb(design::BG))
            .text_color(rgb(design::TEXT))
            .child(
                div()
                    .h(px(2.))
                    .w_full()
                    .bg(design::gradient(90.0, design::PINK, design::CYAN)),
            )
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
