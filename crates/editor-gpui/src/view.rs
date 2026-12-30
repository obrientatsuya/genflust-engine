//! Sprite editor window: black shell around a vellum workbench with
//! the drawing canvas, frames/animation and palette inspector.
use std::time::{Duration, Instant};

use editor_core::{CanvasAction, ShellAction, ShellState};
use gpui::{
    Context, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    Render, Styled, Timer, Window, div, prelude::*, px, rgb,
};

use super::frame_clock::StepClock;
use super::{design, edit_view, inspector, sprite_setup, workspace_view};
use crate::design_copy as copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TextField {
    NewName,
    ImportPath,
    AnimName,
    ColorHex,
}

pub struct EditorView {
    pub(super) shell: ShellState,
    pub(super) canvas_origin: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    pub(super) pan_drag: Option<(f64, f64)>,
    pub(super) command_open: bool,
    pub(super) setup_open: bool,
    pub(super) guide_open: bool,
    pub(super) text_focus: Option<TextField>,
    pub(super) new_name: String,
    pub(super) new_width: u32,
    pub(super) new_height: u32,
    pub(super) new_frames: u32,
    pub(super) import_path: String,
    pub(super) import_frames: u32,
    pub(super) project_w: u32,
    pub(super) project_h: u32,
    pub(super) anim_playing: bool,
    pub(super) anim_tick: u64,
    pub(super) anim_index: Option<usize>,
    pub(super) anim_name: String,
    pub(super) color_hex: String,
    pub(super) clock: StepClock,
    pub(super) last_timer: Instant,
    focus_handle: FocusHandle,
}

impl EditorView {
    pub fn new(shell: ShellState, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        let (project_w, project_h) = shell.project_resolution();
        let view = Self {
            shell,
            canvas_origin: std::rc::Rc::new(std::cell::Cell::new((0.0, 0.0))),
            pan_drag: None,
            command_open: false,
            setup_open: false,
            guide_open: false,
            text_focus: None,
            new_name: String::new(),
            new_width: 32,
            new_height: 32,
            new_frames: 1,
            import_path: String::new(),
            import_frames: 1,
            project_w,
            project_h,
            anim_playing: false,
            anim_tick: 0,
            anim_index: None,
            anim_name: String::new(),
            color_hex: String::new(),
            clock: StepClock::default(),
            last_timer: Instant::now(),
            focus_handle,
        };
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(8)).await;
                if this
                    .update(cx, |view, cx| {
                        view.on_anim_timer(cx);
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        view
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
        if self.text_focus.is_some() && self.handle_text_key(event, cx) {
            return;
        }
        let key = event.keystroke.key.clone();
        let control = event.keystroke.modifiers.control;
        let shift = event.keystroke.modifiers.shift;
        if control && key == "k" {
            self.text_focus = None;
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
        let setup = if self.setup_open {
            div().child(sprite_setup::panel(self, cx))
        } else {
            div()
        };
        let guide = if self.guide_open {
            div().child(sprite_setup::guide_panel())
        } else {
            div()
        };
        div()
            .id("sprite-center-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .min_w(px(0.))
            .p_3()
            .gap_3()
            .overflow_scroll()
            .bg(rgb(design::BG))
            .child(setup)
            .child(guide)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_end()
                    .justify_between()
                    .gap_3()
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_xl()
                                    .font_family(design::font_display())
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(design::TEXT))
                                    .truncate()
                                    .child(doc.name.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(design::font_mono())
                                    .text_color(rgb(design::TEXT_MUTED))
                                    .truncate()
                                    .child(format!(
                                        "{}x{} | {} {} | {} {} | {} {}x{}",
                                        doc.width,
                                        doc.height,
                                        copy::LAYERS,
                                        self.shell.session.layer_count(),
                                        copy::FRAMES,
                                        self.shell.session.frame_count(),
                                        copy::PROJECT,
                                        self.project_w,
                                        self.project_h
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .w(px(220.))
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::TEXT_FAINT))
                            .truncate()
                            .child(
                                doc.png_path
                                    .strip_prefix(&self.shell.workspace.root)
                                    .unwrap_or(&doc.png_path)
                                    .display()
                                    .to_string(),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_2()
                    .bg(rgb(design::PANEL))
                    .border_1()
                    .border_color(rgb(design::BORDER))
                    .flex_shrink_0()
                    .child(edit_view::edit_toolbar(&self.shell, cx))
                    .child(design::divider())
                    .child(self.canvas_area(cx)),
            )
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width);
        let height = f32::from(viewport.height);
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
            .on_drop(
                cx.listener(|this: &mut Self, paths: &gpui::ExternalPaths, _, cx| {
                    this.accept_drop(paths.paths(), cx);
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
            .child(if self.command_open {
                div().child(self.command_menu(cx))
            } else {
                div().flex_shrink_0()
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h(px(0.))
                    .child(workspace_view::workspace_panel(&self.shell, cx))
                    .child(self.center(cx))
                    .child(inspector::inspector_panel(self, cx)),
            )
            .child(self.footer())
    }
}
