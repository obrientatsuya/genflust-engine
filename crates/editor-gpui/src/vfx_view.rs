//! VFX editor window: flat warm-paper workbench around the runtime-identical
//! preview, effects rail and property inspector.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use api::EngineError;
use editor_core::{CurveProperty, VfxSession, Workspace};
use gpui::{
    Context, FocusHandle, FontWeight, IntoElement, KeyDownEvent, ParentElement, Render, Styled,
    Timer, Window, div, prelude::*, px, rgb,
};

use super::frame_clock::StepClock;
use super::{design, vfx_inspector, vfx_metrics, vfx_preview, vfx_sidebar};

pub struct VfxView {
    pub(super) root: PathBuf,
    pub(super) workspace: Workspace,
    pub(super) session: VfxSession,
    pub(super) selected_curve: CurveProperty,
    pub(super) selected_key: usize,
    pub(super) last_error: Option<String>,
    pub(super) command_open: bool,
    clock: StepClock,
    last_timer: Instant,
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
            clock: StepClock::default(),
            last_timer: Instant::now(),
            focus_handle,
        };
        view.session.set_preview_loop(true);
        view.trigger_preview();
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(8)).await;
                if this
                    .update(cx, |view, cx| {
                        view.on_preview_timer(cx);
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

    fn on_preview_timer(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let elapsed_ms = now.duration_since(self.last_timer).as_secs_f64() * 1000.0;
        self.last_timer = now;
        if !self.session.preview_loop() {
            self.clock.reset();
            return;
        }
        let steps = self.clock.advance(elapsed_ms);
        if steps == 0 {
            return;
        }
        for _ in 0..steps {
            let _ = self.session.preview_step(1.0 / 60.0);
        }
        cx.notify();
    }

    pub(super) fn set_preview_loop(&mut self, on: bool) {
        self.session.set_preview_loop(on);
        self.clock.reset();
        self.last_timer = Instant::now();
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
            for _ in 0..12 {
                self.session.preview_step(1.0 / 60.0);
            }
        }
        self.clock.reset();
        self.last_timer = Instant::now();
        self.attempt(result);
    }

    pub(super) fn step_preview(&mut self) {
        let _ = self.session.preview_step(1.0 / 60.0);
        self.clock.reset();
        self.last_timer = Instant::now();
        self.last_error = None;
    }

    pub(super) fn reset_preview(&mut self) {
        self.session.preview_reset();
        self.clock.reset();
        self.last_timer = Instant::now();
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width);
        let height = f32::from(viewport.height);
        div()
            .id("vfx-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this: &mut Self, event: &KeyDownEvent, _, cx| {
                this.handle_key(event, cx);
            }))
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
                    .child(vfx_sidebar::sidebar(self, cx))
                    .child(
                        div()
                            .id("vfx-center-scroll")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap_3()
                            .p_3()
                            .overflow_y_scroll()
                            .bg(rgb(design::BG))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .justify_between()
                                    .gap_3()
                                    .w_full()
                                    .flex_shrink_0()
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
                                                    .child(self.session.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap_1()
                                                    .text_xs()
                                                    .font_family(design::font_mono())
                                                    .text_color(rgb(design::TEXT_MUTED))
                                                    .child(design::icon_glyph(
                                                        design::Icon::LanternFlame,
                                                        design::TEXT_MUTED,
                                                    ))
                                                    .child(crate::design_copy::LIVE_PREVIEW),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .w(px(200.))
                                            .text_xs()
                                            .font_family(design::font_mono())
                                            .text_color(rgb(design::TEXT_FAINT))
                                            .truncate()
                                            .child(
                                                self.session
                                                    .path
                                                    .strip_prefix(&self.workspace.root)
                                                    .unwrap_or(&self.session.path)
                                                    .display()
                                                    .to_string(),
                                            ),
                                    ),
                            )
                            .child(vfx_metrics::cost_kpis(&self.session))
                            .child(
                                design::panel_card()
                                    .flex_shrink_0()
                                    .child(vfx_preview::preview_area(self, cx)),
                            ),
                    )
                    .child(vfx_inspector::inspector(self, cx)),
            )
            .child(self.footer())
    }
}
