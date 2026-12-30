//! Live View editing interactions: drag components onto entities, drag
//! numeric fields to change values, +/- steps, and validated scene saves.
use gpui::{
    Context, Half, IntoElement, ParentElement, Pixels, Point, Render, Styled, Window, div, px, rgb,
};

use super::design;
use super::live_view::{LiveView, NumericDrag};
use crate::design_copy as copy;

#[derive(Clone)]
pub(super) struct ComponentDrag {
    pub name: &'static str,
}

pub(super) struct DragGhost {
    pub label: &'static str,
    pub position: Point<Pixels>,
}

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let size = gpui::size(px(118.), px(24.));
        div()
            .pl(self.position.x - size.width.half())
            .pt(self.position.y - size.height.half())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(size.width)
                    .h(size.height)
                    .bg(rgb(design::GOLD))
                    .border_1()
                    .border_color(rgb(design::INK))
                    .text_color(rgb(design::GOLD_TEXT))
                    .font_family(design::font_mono())
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_xs()
                    .child(format!("{} {}", copy::DROP, self.label)),
            )
    }
}

impl LiveView {
    pub(super) fn start_numeric_drag(
        &mut self,
        key: &str,
        comp: &str,
        field: &str,
        text: &str,
        start_x: f32,
        cx: &mut Context<Self>,
    ) {
        let Ok(value) = text.parse::<f64>() else {
            return;
        };
        self.drag_numeric = Some(NumericDrag {
            key: key.to_string(),
            comp: comp.to_string(),
            field: field.to_string(),
            start_x,
            start_value: value,
            is_float: text.contains('.'),
            last_text: text.to_string(),
            changed: false,
        });
        cx.notify();
    }

    pub(super) fn update_numeric_drag(
        &mut self,
        drag: &NumericDrag,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let dx = f32::from(position.x) - drag.start_x;
        let raw_value = drag.start_value + f64::from(dx) / 10.0;
        let text = if drag.is_float {
            format_number((raw_value * 100.0).round() / 100.0)
        } else {
            format!("{}", raw_value.round() as i64)
        };
        if text == drag.last_text {
            return;
        }
        let key = drag.key.clone();
        let comp = drag.comp.clone();
        let field = drag.field.clone();
        let Some(scene) = self.scene.as_mut() else {
            return;
        };
        match scene.set_field(&key, &comp, &field, &text) {
            Ok(_) => {
                if let Some(active) = self.drag_numeric.as_mut() {
                    active.last_text = text.clone();
                    active.changed = true;
                }
                self.status = Some((false, format!("{key}.{field} = {text}")));
            }
            Err(err) => {
                self.status = Some((true, format!("{}: {}", err.code, err.msg)));
            }
        }
        cx.notify();
    }

    pub(super) fn finish_numeric_drag(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.drag_numeric.take() else {
            return;
        };
        if !drag.changed {
            return;
        }
        let msg = format!("{}.{} {}", drag.key, drag.field, copy::SAVED);
        self.commit_scene_change(msg);
        cx.notify();
    }

    pub(super) fn step_field(
        &mut self,
        key: &str,
        comp: &str,
        field: &str,
        current: &str,
        delta: f64,
        cx: &mut Context<Self>,
    ) {
        let next = if current.contains('.') {
            let Ok(value) = current.parse::<f64>() else {
                return;
            };
            format_number((value + delta).max(0.0))
        } else {
            let Ok(value) = current.parse::<i64>() else {
                return;
            };
            format!("{}", (value as f64 + delta).max(0.0) as i64)
        };
        let Some(scene) = self.scene.as_mut() else {
            return;
        };
        match scene.set_field(key, comp, field, &next) {
            Ok(msg) => self.commit_scene_change(msg),
            Err(err) => {
                self.status = Some((true, format!("{}: {}", err.code, err.msg)));
            }
        }
        cx.notify();
    }

    pub(super) fn drop_component(
        &mut self,
        entity: &str,
        comp: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.selected_entity = Some(entity.to_string());
        let Some(scene) = self.scene.as_mut() else {
            return;
        };
        match scene.add_component(entity, comp) {
            Ok(msg) => self.commit_scene_change(msg),
            Err(err) => {
                self.status = Some((true, format!("{}: {}", err.code, err.msg)));
            }
        }
        cx.notify();
    }

    fn commit_scene_change(&mut self, msg: String) {
        let saved = match self.scene.as_mut() {
            Some(scene) => scene.save(),
            None => return,
        };
        match saved {
            Ok(()) => {
                self.backend.restart();
                self.frame = self.backend.frame();
                self.status = Some((false, format!("{msg} | {}", copy::SAVED)));
            }
            Err(err) => {
                self.status = Some((true, format!("{}: {}", err.code, err.msg)));
            }
        }
    }
}

fn format_number(value: f64) -> String {
    let fixed = format!("{value:.2}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    if trimmed.contains('.') {
        trimmed.to_string()
    } else {
        format!("{trimmed}.0")
    }
}
