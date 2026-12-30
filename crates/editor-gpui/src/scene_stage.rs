//! Scene editor viewport: fast canvas painting for editor-only entity markers
//! (no framebuffer/game export), click selection and Transform drag in game
//! coordinates, plus the concrete pending-changes diff panel.
use editor_core::SceneEntityView;
use gpui::{
    Bounds, Context, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement,
    Styled, Window, canvas, div, fill, point, prelude::*, px, rgb, size,
};

use super::design;
use super::scene_view::{DragState, SceneView};

const WORLD_W: f32 = 320.0;
const WORLD_H: f32 = 180.0;

pub(super) fn stage(view: &SceneView, cx: &mut Context<SceneView>) -> impl IntoElement {
    let entities = view.doc.entities();
    let selected = view.selected.clone();
    let geom = view.stage_geom.clone();
    let surface = canvas(
        move |bounds: Bounds<gpui::Pixels>, _window: &mut Window, _cx: &mut gpui::App| {
            let (ox, oy, scale) = layout(bounds);
            geom.set((
                f32::from(bounds.origin.x) + ox,
                f32::from(bounds.origin.y) + oy,
                scale,
            ));
        },
        move |bounds: Bounds<gpui::Pixels>, (), window: &mut Window, _cx: &mut gpui::App| {
            paint(bounds, window, &entities, selected.as_deref());
        },
    )
    .size_full();

    div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .bg(rgb(design::PANEL))
        .border_1()
        .border_color(rgb(design::BORDER))
        .p_2()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .px_1()
                .child(design::section_header(crate::design_copy::STAGE, None))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_FAINT))
                        .child(crate::design_ascii::STAGE_CORNER)
                        .child(format!(
                            "{WORLD_W:.0}x{WORLD_H:.0} | {}",
                            crate::design_copy::DRAG
                        )),
                ),
        )
        .child(
            div()
                .id("scene-stage")
                .w_full()
                .h(px(340.))
                .overflow_hidden()
                .bg(rgb(design::INK_DEEP))
                .border_1()
                .border_color(rgb(design::INK_DEEP))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this: &mut SceneView, event: &MouseDownEvent, _, cx| {
                        this.search_focus = false;
                        let Some(world) = world_at(
                            this,
                            f32::from(event.position.x),
                            f32::from(event.position.y),
                        ) else {
                            return;
                        };
                        let entities = this.doc.entities();
                        let hit = entities
                            .iter()
                            .filter_map(|e| {
                                let (ex, ey) = entity_xy(e);
                                let dist =
                                    (ex - world.0 as f64).powi(2) + (ey - world.1 as f64).powi(2);
                                (dist <= 14.0 * 14.0).then_some((e.key.clone(), ex, ey, dist))
                            })
                            .min_by(|a, b| {
                                a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal)
                            });
                        if let Some((key, ex, ey, _)) = hit {
                            this.selected = Some(key.clone());
                            this.drag = Some(DragState {
                                key,
                                start_world: (world.0 as f64, world.1 as f64),
                                start_entity: (ex, ey),
                            });
                        }
                        cx.notify();
                    }),
                )
                .child(surface),
        )
}

pub(super) fn on_mouse_move(
    view: &mut SceneView,
    event: &MouseMoveEvent,
    cx: &mut Context<SceneView>,
) {
    if event.pressed_button != Some(MouseButton::Left) {
        return;
    }
    let Some(drag) = view.drag.clone() else {
        return;
    };
    let Some(world) = world_at(
        view,
        f32::from(event.position.x),
        f32::from(event.position.y),
    ) else {
        return;
    };
    let nx = (drag.start_entity.0 + (world.0 as f64 - drag.start_world.0)).round();
    let ny = (drag.start_entity.1 + (world.1 as f64 - drag.start_world.1)).round();
    let result = view.doc.set_transform(&drag.key, nx, ny);
    view.set_result(result);
    cx.notify();
}

fn layout(bounds: Bounds<gpui::Pixels>) -> (f32, f32, f32) {
    let bw = f32::from(bounds.size.width).max(1.0);
    let bh = f32::from(bounds.size.height).max(1.0);
    let scale = (bw / WORLD_W).min(bh / WORLD_H).max(0.1);
    let ox = (bw - WORLD_W * scale) / 2.0;
    let oy = (bh - WORLD_H * scale) / 2.0;
    (ox, oy, scale)
}

fn world_at(view: &SceneView, px_x: f32, px_y: f32) -> Option<(f32, f32)> {
    let (ox, oy, scale) = view.stage_geom.get();
    let scale = scale.max(0.1);
    let x = (px_x - ox) / scale;
    let y = (px_y - oy) / scale;
    (x >= 0.0 && y >= 0.0 && x <= WORLD_W && y <= WORLD_H).then_some((x, y))
}

fn entity_xy(entity: &SceneEntityView) -> (f64, f64) {
    let comp = entity.components.iter().find(|c| c.name == "transform");
    let read = |name: &str| {
        comp.and_then(|c| c.fields.iter().find(|f| f.name == name))
            .and_then(|f| f.value.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    (read("x"), read("y"))
}

fn paint(
    bounds: Bounds<gpui::Pixels>,
    window: &mut Window,
    entities: &[SceneEntityView],
    selected: Option<&str>,
) {
    let (ox, oy, scale) = layout(bounds);
    let origin = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let bw = f32::from(bounds.size.width).max(1.0);
    let bh = f32::from(bounds.size.height).max(1.0);
    quad(window, origin, 0.0, 0.0, bw, bh, design::INK_DEEP);
    // World frame.
    quad(
        window,
        origin,
        ox,
        oy,
        WORLD_W * scale,
        WORLD_H * scale,
        design::INK,
    );
    let mut gx = 0.0f32;
    while gx <= WORLD_W {
        let major = (gx as i32) % 64 == 0;
        quad(
            window,
            origin,
            ox + gx * scale,
            oy,
            1.0,
            WORLD_H * scale,
            if major {
                design::INK_LINE
            } else {
                design::INK_RAIL
            },
        );
        gx += 16.0;
    }
    let mut gy = 0.0f32;
    while gy <= WORLD_H {
        let major = (gy as i32) % 64 == 0;
        quad(
            window,
            origin,
            ox,
            oy + gy * scale,
            1.0,
            WORLD_W * scale,
            if major {
                design::INK_LINE
            } else {
                design::INK_RAIL
            },
        );
        gy += 16.0;
    }
    for entity in entities {
        let (x, y) = entity_xy(entity);
        let sx = ox + (x as f32 - 5.0) * scale;
        let sy = oy + (y as f32 - 5.0) * scale;
        if entity.has_sprite {
            // Sprite entities: solid white cell on the black stage.
            quad(
                window,
                origin,
                sx,
                sy,
                12.0 * scale,
                12.0 * scale,
                design::MARKER,
            );
        } else {
            // Logic entities: hollow white frame (shape, not colour, differs).
            let x = sx + 2.0;
            let y = sy + 2.0;
            let side = 8.0 * scale;
            let t = 2.0f32.max(scale);
            for (rx, ry, rw, rh) in [
                (x, y, side, t),
                (x, y + side - t, side, t),
                (x, y, t, side),
                (x + side - t, y, t, side),
            ] {
                quad(window, origin, rx, ry, rw, rh, design::MARKER);
            }
        }
        if selected == Some(entity.key.as_str()) {
            let pad = 4.0;
            let x0 = ox + (x as f32 - 5.0 - pad) * scale;
            let y0 = oy + (y as f32 - 5.0 - pad) * scale;
            let w = (12.0 + pad * 2.0) * scale;
            let t = 2.0;
            let l = 9.0f32;
            for (rx, ry, rw, rh) in [
                (x0, y0, l, t),
                (x0, y0, t, l),
                (x0 + w - l, y0, l, t),
                (x0 + w - t, y0, t, l),
                (x0, y0 + w - t, l, t),
                (x0, y0 + w - l, t, l),
                (x0 + w - l, y0 + w - t, l, t),
                (x0 + w - t, y0 + w - l, t, l),
            ] {
                quad(window, origin, rx, ry, rw, rh, design::MARKER);
            }
        }
    }
}

fn quad(window: &mut Window, origin: (f32, f32), x: f32, y: f32, w: f32, h: f32, color: u32) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let bounds = Bounds::new(
        point(px(origin.0 + x), px(origin.1 + y)),
        size(px(w), px(h)),
    );
    window.paint_quad(fill(bounds, rgb(color)));
}
