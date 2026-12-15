//! Janela do editor de VFX (ENG-08): chrome Linear-like + workspace/canvas/
//! inspetor Zed-like com design system RCD compartilhado (`design.rs`).
use std::path::{Path, PathBuf};

use api::EngineError;
use editor_core::{CurveProperty, VfxSession, Workspace};
use gpui::{
    Context, FocusHandle, FontWeight, IntoElement, KeyDownEvent, ParentElement, Render, Styled,
    Window, div, prelude::*, px, rgb,
};

use super::{design, vfx_inspector, vfx_preview, vfx_sidebar};

pub struct VfxView {
    pub(super) root: PathBuf,
    pub(super) workspace: Workspace,
    pub(super) session: VfxSession,
    pub(super) selected_curve: CurveProperty,
    pub(super) selected_key: usize,
    pub(super) last_error: Option<String>,
    pub(super) command_open: bool,
    focus_handle: FocusHandle,
}

impl VfxView {
    pub fn new(
        session: VfxSession,
        root: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let workspace = Workspace::scan(root).unwrap_or(Workspace {
            root: root.to_path_buf(),
            files: Vec::new(),
            sprites: Vec::new(),
            scenes: Vec::new(),
            controllers: Vec::new(),
            systems: Vec::new(),
        });
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        let mut view = Self {
            root: root.to_path_buf(),
            workspace,
            session,
            selected_curve: CurveProperty::Size,
            selected_key: 0,
            last_error: None,
            command_open: false,
            focus_handle,
        };
        view.trigger_preview();
        view
    }

    pub(super) fn attempt<R>(&mut self, result: Result<R, EngineError>) {
        if let Err(err) = result {
            self.last_error = Some(format!("{}: {}", err.code, err.msg));
        } else {
            self.last_error = None;
        }
    }

    pub(super) fn trigger_preview(&mut self) {
        self.session.preview_reset();
        let result = self.session.trigger_preview();
        if result.is_ok() {
            for _ in 0..4 {
                self.session.preview_step(1.0 / 60.0);
            }
        }
        self.attempt(result);
    }

    pub(super) fn step_preview(&mut self) {
        let _ = self.session.preview_step(1.0 / 60.0);
        self.last_error = None;
    }

    pub(super) fn reset_preview(&mut self) {
        self.session.preview_reset();
        self.last_error = None;
    }

    pub(super) fn open_effect(&mut self, name: &str) {
        match VfxSession::open_existing(&self.root, name) {
            Ok(session) => {
                self.session = session;
                self.selected_curve = CurveProperty::Size;
                self.selected_key = 0;
                self.last_error = None;
                self.trigger_preview();
            }
            Err(err) => self.last_error = Some(format!("{}: {}", err.code, err.msg)),
        }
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
        if key == "escape" {
            self.command_open = false;
            cx.notify();
        } else if control && key == "s" {
            let result = self.session.save();
            self.attempt(result);
            cx.notify();
        } else if control && key == "z" {
            if shift {
                self.session.redo();
            } else {
                self.session.undo();
            }
            self.last_error = None;
            cx.notify();
        } else if control && key == "y" {
            self.session.redo();
            self.last_error = None;
            cx.notify();
        } else if key == " " {
            self.trigger_preview();
            cx.notify();
        } else if key == "." {
            self.step_preview();
            cx.notify();
        }
    }
}

impl Render for VfxView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("vfx-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this: &mut Self, event: &KeyDownEvent, _, cx| {
                this.handle_key(event, cx);
            }))
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(design::BG))
            .text_color(rgb(design::TEXT))
            .child(self.header(cx))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h(px(0.))
                    .child(vfx_sidebar::sidebar(self, cx))
                    .child(
                        div()
                            .id("vfx-center-scroll")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap_2()
                            .p_3()
                            .overflow_y_scroll()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_weight(FontWeight::BOLD)
                                            .child(format!("Efeito · {}", self.session.name)),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(design::TEXT_FAINT))
                                            .child(self.session.path.display().to_string()),
                                    ),
                            )
                            .child(vfx_sidebar::cost_kpis(&self.session))
                            .child(
                                design::panel_card()
                                    .child(design::section_header(
                                        "Preview em loop",
                                        Some(
                                            "mesmo motor do runtime · determinístico por seed"
                                                .into(),
                                        ),
                                    ))
                                    .child(vfx_preview::preview_area(self, cx)),
                            ),
                    )
                    .child(vfx_inspector::inspector(self, cx)),
            )
            .child(if self.command_open {
                div().child(self.command_menu(cx))
            } else {
                div()
            })
            .child(self.footer())
    }
}
