//! Painéis do shell e atalhos de canvas: Workspace (lateral), Asset
//! (documento/canvas/preview/metadados) e Commands/status. Renderização GPUI.

use editor_core::{CanvasAction, ShellAction, ShellState};
use gpui::{
    Context, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    Render, Styled, Window, div, prelude::*, rgb,
};

use super::{canvas_view, workspace_view};

pub struct EditorView {
    pub(super) shell: ShellState,
    pub(super) canvas_origin: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    pub(super) pan_drag: Option<(f64, f64)>,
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
            focus_handle,
        }
    }

    fn run_action(&mut self, action: ShellAction) {
        if let Err(err) = self.shell.apply(action) {
            self.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
        }
    }

    pub(super) fn apply_canvas(&mut self, action: CanvasAction) {
        self.shell.apply_canvas(action);
    }

    fn handle_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.clone();
        if let Some(action) = self.shell.keymap.lookup(&key) {
            self.shell.apply_canvas(action);
            cx.notify();
        }
    }

    fn header(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .border_1()
            .border_color(rgb(0x313244))
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .child(self.shell.title()),
            )
            .child(div().text_sm().text_color(rgb(0x9399b2)).child(format!(
                "rev {} · {}",
                self.shell.document.revision,
                self.shell.document.png_path.display()
            )))
    }

    fn asset_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let doc = &self.shell.document;
        let meta = &doc.meta;
        let pivot = meta
            .pivot
            .map(|p| format!("{},{}", p[0], p[1]))
            .unwrap_or_else(|| "-".into());
        let hitbox = meta
            .hitbox
            .map(|h| format!("{},{},{},{}", h[0], h[1], h[2], h[3]))
            .unwrap_or_else(|| "-".into());
        let animations = meta
            .animations
            .iter()
            .map(|a| format!("{}:{}-{}@{}", a.name, a.from, a.to, a.fps))
            .collect::<Vec<_>>()
            .join(", ");
        div()
            .id("asset-panel")
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .p_4()
            .gap_3()
            .overflow_y_scroll()
            .bg(rgb(0x11111b))
            .text_color(rgb(0xcdd6f4))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_lg()
                            .child(format!("Asset — {}", doc.name)),
                    )
                    .child(format!(
                        "{}x{} · sidecar: {}",
                        doc.width,
                        doc.height,
                        doc.sidecar_path.display()
                    ))
                    .child(format!(
                        "frames {} · fps {} · tags {}",
                        meta.frames,
                        meta.fps,
                        if meta.tags.is_empty() {
                            "-".into()
                        } else {
                            meta.tags.join(",")
                        }
                    ))
                    .child(format!(
                        "pivô {pivot} · hitbox {hitbox} · animações {}",
                        if animations.is_empty() {
                            "-".into()
                        } else {
                            animations
                        }
                    )),
            )
            .child(canvas_view::toolbar(&self.shell, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(rgb(0x313244))
                    .rounded_md()
                    .p_2()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x9399b2))
                            .child("Canvas pixel-perfect (paleta do projeto)"),
                    )
                    .child(self.canvas_area(cx)),
            )
    }

    fn status_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = ShellAction::all().into_iter().map(|action| {
            div()
                .id(action.label())
                .px_3()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .bg(rgb(0x313244))
                .text_color(rgb(0xcdd6f4))
                .on_click(cx.listener(move |this: &mut Self, _, _, cx| {
                    this.run_action(action);
                    cx.notify();
                }))
                .child(action.label())
        });
        let diag = if let Some(err) = &self.shell.last_error {
            div().text_color(rgb(0xf38ba8)).child(err.clone())
        } else if let Some(first) = self.shell.diagnostics.first() {
            div().text_color(rgb(0xf9e2af)).child(format!(
                "{} ({} diagnóstico(s))",
                first,
                self.shell.diagnostics.len()
            ))
        } else {
            div()
                .text_color(rgb(0xa6e3a1))
                .child(self.shell.status.clone())
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
            .gap_3()
            .bg(rgb(0x1e1e2e))
            .border_1()
            .border_color(rgb(0x313244))
            .text_sm()
            .child(diag)
            .child(div().flex().flex_row().gap_2().children(buttons))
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
            .bg(rgb(0x11111b))
            .text_color(rgb(0xcdd6f4))
            .child(self.header())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .child(workspace_view::workspace_panel(&self.shell, cx))
                    .child(self.asset_panel(cx)),
            )
            .child(self.status_panel(cx))
    }
}
