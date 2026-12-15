//! Interactive Live View: streamable, human-usable monochrome workbench with
//! the real-time game, scene editing, agent feed and timeline.
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use editor_core::SceneDoc;
use gpui::{
    Context, FocusHandle, IntoElement, KeyDownEvent, KeyUpEvent, MouseButton, MouseMoveEvent,
    ParentElement, Render, Styled, Timer, Window, div, prelude::*, px, rgb,
};
use live::agent::AgentAction;

use super::design;
use super::frame_clock::StepClock;
use super::live_backend::{LiveBackend, LiveFrame};

#[derive(Debug, Clone)]
pub(super) struct NumericDrag {
    pub key: String,
    pub comp: String,
    pub field: String,
    pub start_x: f32,
    pub start_value: f64,
    pub is_float: bool,
    pub last_text: String,
    pub changed: bool,
}

pub struct LiveView {
    pub(super) backend: Box<dyn LiveBackend>,
    pub(super) root: PathBuf,
    pub(super) project_name: String,
    pub(super) calm: bool,
    pub(super) paused: bool,
    pub(super) scene: Option<SceneDoc>,
    pub(super) selected_entity: Option<String>,
    pub(super) selected_action: Option<usize>,
    pub(super) actions: Vec<AgentAction>,
    pub(super) frame: LiveFrame,
    pub(super) click_mark: Option<(i32, i32)>,
    pub(super) click_age: u32,
    pub(super) status: Option<(bool, String)>,
    pub(super) drag_numeric: Option<NumericDrag>,
    pub(super) timeline_drag: bool,
    pub(super) timeline_geom: Rc<Cell<(f32, f32)>>,
    pub(super) game_geom: Rc<Cell<(f32, f32, f32)>>,
    pub(super) keys_down: Vec<String>,
    pub(super) focus_handle: FocusHandle,
    pub(super) clock: StepClock,
    pub(super) last_timer: Instant,
    pub(super) scene_poll: u32,
    pub(super) scene_dirty: bool,
}

impl LiveView {
    pub(super) fn new(
        backend: Box<dyn LiveBackend>,
        root: &std::path::Path,
        project_name: &str,
        calm: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        let scene = SceneDoc::open(root).ok().flatten();
        let selected_entity = scene.as_ref().and_then(preferred_entity);
        let frame = backend.frame();
        let mut view = Self {
            backend,
            root: root.to_path_buf(),
            project_name: project_name.to_string(),
            calm,
            paused: false,
            scene,
            selected_entity,
            selected_action: None,
            actions: Vec::new(),
            frame,
            click_mark: None,
            click_age: 0,
            status: None,
            drag_numeric: None,
            timeline_drag: false,
            timeline_geom: Rc::new(Cell::new((0.0, 1.0))),
            game_geom: Rc::new(Cell::new((0.0, 0.0, 1.0))),
            keys_down: Vec::new(),
            focus_handle,
            clock: StepClock::default(),
            last_timer: Instant::now(),
            scene_poll: 0,
            scene_dirty: false,
        };
        view.refresh_scene_from_disk();
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(8)).await;
                if this
                    .update(cx, |view, cx| {
                        view.on_timer(cx);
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

    fn on_timer(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let elapsed_ms = now.duration_since(self.last_timer).as_secs_f64() * 1000.0;
        self.last_timer = now;
        let mut notify = false;
        let steps = if self.paused {
            self.clock.reset();
            self.backend.tick(0);
            0
        } else {
            let steps = self.clock.advance(elapsed_ms);
            if steps == 0 {
                self.backend.tick(0);
            } else {
                for _ in 0..steps {
                    self.backend.tick(16);
                }
            }
            steps
        };
        let actions = self.backend.drain_actions();
        if !actions.is_empty() {
            self.apply_actions(actions);
            notify = true;
        }
        if steps > 0 || notify {
            self.frame = self.backend.frame();
            if steps > 0 && self.click_mark.is_some() {
                self.click_age = self.click_age.saturating_add(steps);
                if self.click_age > if self.calm { 20 } else { 75 } {
                    self.click_mark = None;
                }
            }
            notify = true;
        }
        self.scene_poll = self.scene_poll.wrapping_add(1);
        if self.scene_dirty || self.scene_poll >= 30 {
            self.scene_poll = 0;
            self.scene_dirty = false;
            if self.refresh_scene_from_disk() {
                notify = true;
            }
        }
        if notify {
            cx.notify();
        }
    }
}

impl Render for LiveView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width);
        let height = f32::from(viewport.height);
        let on_move_root = cx.listener(|this: &mut Self, event: &MouseMoveEvent, _, cx| {
            this.on_mouse_move(event, cx);
        });
        let on_mouse_up_root = cx.listener(|this: &mut Self, _, _, cx| {
            this.finish_numeric_drag(cx);
        });
        div()
            .id("live-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this: &mut Self, event: &KeyDownEvent, _, cx| {
                this.on_key_down(event, cx);
            }))
            .on_key_up(cx.listener(|this: &mut Self, event: &KeyUpEvent, _, _| {
                this.on_key_up(event);
            }))
            .on_mouse_move(on_move_root)
            .on_mouse_up(MouseButton::Left, on_mouse_up_root)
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
                    .child(super::live_scene::left_rail(self, cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap_2()
                            .p_2()
                            .child(super::live_canvas::stage(self, cx))
                            .child(super::live_timeline::panel(self, cx)),
                    )
                    .child(super::live_feed::right_rail(self, cx)),
            )
            .child(self.footer())
    }
}

pub(super) fn preferred_entity(scene: &SceneDoc) -> Option<String> {
    let entities = scene.entities();
    entities
        .iter()
        .find(|e| e.key == "player")
        .or_else(|| entities.first())
        .map(|e| e.key.clone())
}

pub(super) fn overlay_at(frame: &LiveFrame, x: f32, y: f32) -> Option<String> {
    frame
        .overlays
        .iter()
        .rev()
        .find(|o| x >= o.x && y >= o.y && x <= o.x + o.w.max(14.0) && y <= o.y + o.h.max(14.0))
        .map(|o| o.key.clone())
}

pub(super) fn normalize_key(raw: &str) -> String {
    match raw {
        " " | "spacebar" => "space".into(),
        other => other.to_string(),
    }
}
