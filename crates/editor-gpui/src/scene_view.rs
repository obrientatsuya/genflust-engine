//! Scene editor window (phase 9): schema-driven scene outliner, editor-only
//! viewport/markers, component/relations inspector and explicit save.
use std::path::Path;

use editor_core::SceneDoc;
use gpui::{
    Context, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton, MouseMoveEvent,
    ParentElement, Render, Styled, Window, div, prelude::*, px, rgb,
};

use super::{design, scene_inspector, scene_pending, scene_rail, scene_stage};
use crate::design_copy as copy;

#[derive(Debug, Clone)]
pub(super) struct DragState {
    pub key: String,
    pub start_world: (f64, f64),
    pub start_entity: (f64, f64),
}

pub struct SceneView {
    pub(super) doc: SceneDoc,
    pub(super) selected: Option<String>,
    pub(super) search: String,
    pub(super) search_focus: bool,
    pub(super) status: (bool, String),
    pub(super) stage_geom: std::rc::Rc<std::cell::Cell<(f32, f32, f32)>>,
    pub(super) drag: Option<DragState>,
    focus_handle: FocusHandle,
}

impl SceneView {
    pub fn new(
        mut doc: SceneDoc,
        root: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        let selected = doc
            .search_entities("player")
            .into_iter()
            .next()
            .map(|e| e.key.clone())
            .or_else(|| doc.entities().into_iter().next().map(|e| e.key.clone()));
        let status = match doc.diagnostics().into_iter().next() {
            Some(err) => (true, format!("{}: {}", err.code, err.msg)),
            None => (false, format!("{}: {}", copy::SCENE_OPEN, doc.rel_path())),
        };
        let _ = &mut doc;
        let _ = root;
        Self {
            doc,
            selected,
            search: String::new(),
            search_focus: false,
            status,
            stage_geom: std::rc::Rc::new(std::cell::Cell::new((0.0, 0.0, 1.0))),
            drag: None,
            focus_handle,
        }
    }

    pub(super) fn set_result(&mut self, result: Result<String, api::EngineError>) {
        self.status = match result {
            Ok(msg) => (false, msg),
            Err(err) => (
                true,
                format!("{}: {} | {}: {}", err.code, err.msg, copy::FIX, err.fix),
            ),
        };
    }

    pub(super) fn ensure_selection(&mut self) {
        let keys: Vec<String> = self.doc.entities().into_iter().map(|e| e.key).collect();
        if let Some(selected) = &self.selected {
            if !keys.contains(selected) {
                self.selected = keys.first().cloned();
            }
        } else {
            self.selected = keys.first().cloned();
        }
    }

    pub(super) fn insert_preset(&mut self, preset: &str, cx: &mut Context<Self>) {
        let mut key = preset.to_string();
        let mut n = 1;
        while self.doc.entity(&key).is_some() {
            key = format!("{preset}_{n}");
            n += 1;
        }
        let pos = if SceneDoc::preset_declares_transform(preset) {
            Some((160.0, 90.0))
        } else {
            None
        };
        let result = self.doc.insert_entity(&key, preset, pos);
        if result.is_ok() {
            self.selected = Some(key);
        }
        self.set_result(result);
        cx.notify();
    }

    pub(super) fn save(&mut self) {
        let result = self
            .doc
            .save()
            .map(|_| format!("{} {}", copy::SAVED, self.doc.rel_path()));
        self.set_result(result);
    }

    pub(super) fn reload(&mut self) {
        match self.doc.reload() {
            Ok(true) => {
                self.ensure_selection();
                self.status = (false, copy::RELOADED.into());
            }
            Ok(false) => self.status = (false, copy::UNCHANGED.into()),
            Err(err) => self.set_result(Err(err)),
        }
    }

    fn handle_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.clone();
        let control = event.keystroke.modifiers.control;
        let shift = event.keystroke.modifiers.shift;
        if self.search_focus {
            if key == "escape" {
                self.search_focus = false;
            } else if key == "backspace" {
                self.search.pop();
            } else if key == "space" {
                self.search.push(' ');
            } else if !control && key.chars().count() == 1 {
                self.search.push_str(&key);
            }
            cx.notify();
            return;
        }
        if control && key == "s" {
            self.save();
        } else if control && key == "z" {
            if shift {
                self.doc.redo();
            } else {
                self.doc.undo();
            }
            self.ensure_selection();
            self.status = (false, copy::HISTORY_UPDATED.into());
        } else if control && key == "y" {
            self.doc.redo();
            self.ensure_selection();
            self.status = (false, copy::HISTORY_UPDATED.into());
        } else if control && key == "r" {
            self.reload();
        } else if key == "escape" {
            self.search_focus = false;
            self.search.clear();
        }
        cx.notify();
    }
}

impl Render for SceneView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width);
        let height = f32::from(viewport.height);
        let pending = self.doc.pending_diff();
        div()
            .id("scene-root")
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
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this: &mut Self, _, _, cx| {
                    if this.drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(
                cx.listener(|this: &mut Self, event: &MouseMoveEvent, _, cx| {
                    scene_stage::on_mouse_move(this, event, cx);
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
                    .child(scene_rail::left_rail(self, cx))
                    .child(
                        div()
                            .id("scene-center-scroll")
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
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .child(design::icon_glyph(
                                                design::Icon::Tower,
                                                design::TEXT,
                                            ))
                                            .child(
                                                div()
                                                    .text_xl()
                                                    .font_family(design::font_display())
                                                    .font_weight(FontWeight::BOLD)
                                                    .child(self.doc.scene_name()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_family(design::font_mono())
                                            .text_color(rgb(design::TEXT_MUTED))
                                            .child(format!(
                                                "{} {} | {}",
                                                self.doc.entities().len(),
                                                copy::ENTITIES,
                                                self.doc.rel_path()
                                            )),
                                    ),
                            )
                            .child(scene_stage::stage(self, cx))
                            .child(scene_pending::pending_panel(&pending)),
                    )
                    .child(scene_inspector::inspector(self, cx)),
            )
            .child(self.footer())
    }
}
