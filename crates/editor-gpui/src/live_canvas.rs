//! Game stage for Live View: nearest-neighbour framebuffer painting (run
//! length quads) on a dark light-table mat with crop marks, selection
//! brackets, agent click ring and click-to-select.
use gpui::{
    Bounds, Context, IntoElement, MouseButton, MouseDownEvent, ParentElement, Styled, Window,
    canvas, div, fill, point, prelude::*, px, rgb, size,
};

use super::design;
use super::live_backend::LiveFrame;
use super::live_view::{LiveView, overlay_at};

pub(super) fn stage(view: &LiveView, cx: &mut Context<LiveView>) -> impl IntoElement {
    let frame = view.frame.clone();
    let frame_w = frame.width.max(1);
    let frame_h = frame.height.max(1);
    let selected = view.selected_entity.clone();
    let click = view.click_mark;
    let geom = view.game_geom.clone();
    let surface = canvas(
        move |bounds: Bounds<gpui::Pixels>, _window: &mut Window, _cx: &mut gpui::App| {
            let (ox, oy, scale) = layout(bounds, frame_w, frame_h);
            geom.set((
                f32::from(bounds.origin.x) + ox,
                f32::from(bounds.origin.y) + oy,
                scale,
            ));
        },
        move |bounds: Bounds<gpui::Pixels>, (), window: &mut Window, _cx: &mut gpui::App| {
            paint(bounds, window, &frame, selected.as_deref(), click);
        },
    )
    .size_full();

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.))
        .min_w(px(0.))
        .overflow_hidden()
        .bg(rgb(design::PANEL))
        .border_1()
        .border_color(rgb(design::BORDER))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .px_3()
                .py_2()
                .border_b_1()
                .border_color(rgb(design::BORDER))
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
                            "{frame_w}x{frame_h} | {}",
                            crate::design_copy::NEAREST
                        )),
                ),
        )
        .child(
            div()
                .id("live-game")
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .overflow_hidden()
                .bg(rgb(design::INK_DEEP))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this: &mut LiveView, event: &MouseDownEvent, window, cx| {
                        window.focus(&this.focus_handle);
                        let (gx, gy, scale) = this.game_geom.get();
                        let fx = (f32::from(event.position.x) - gx) / scale.max(1.0);
                        let fy = (f32::from(event.position.y) - gy) / scale.max(1.0);
                        if fx >= 0.0
                            && fy >= 0.0
                            && fx < this.frame.width as f32
                            && fy < this.frame.height as f32
                        {
                            this.click_mark = Some((fx as i32, fy as i32));
                            this.click_age = 0;
                            if let Some(key) = overlay_at(&this.frame, fx, fy) {
                                this.selected_entity = Some(key);
                            }
                        }
                        cx.notify();
                    }),
                )
                .child(surface),
        )
}

fn layout(bounds: Bounds<gpui::Pixels>, frame_w: u32, frame_h: u32) -> (f32, f32, f32) {
    let bw = f32::from(bounds.size.width).max(1.0);
    let bh = f32::from(bounds.size.height).max(1.0);
    let fw = frame_w.max(1) as f32;
    let fh = frame_h.max(1) as f32;
    let fit = (bw / fw).min(bh / fh);
    let scale = (fit + 0.04).floor().max(1.0);
    let ox = ((bw - fw * scale) / 2.0).max(0.0);
    let oy = ((bh - fh * scale) / 2.0).max(0.0);
    (ox, oy, scale)
}

fn paint(
    bounds: Bounds<gpui::Pixels>,
    window: &mut Window,
    frame: &LiveFrame,
    selected: Option<&str>,
    click: Option<(i32, i32)>,
) {
    let (ox, oy, scale) = layout(bounds, frame.width, frame.height);
    let origin = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let bw = f32::from(bounds.size.width).max(1.0);
    let bh = f32::from(bounds.size.height).max(1.0);
    quad(window, origin, 0.0, 0.0, bw, bh, design::INK_DEEP);
    let fw = frame.width.max(1) as usize;
    let fh = frame.height.max(1) as usize;
    if frame.pixels.len() < fw * fh {
        return;
    }
    let gw = frame.width as f32 * scale;
    let gh = frame.height as f32 * scale;
    // Registration crop marks on the light-table mat around the game.
    let mark = design::INK_LINE;
    let gap = 7.0f32;
    let len = 11.0f32;
    for (mx, my, dx, dy) in [
        (ox - gap, oy - gap, -1.0f32, 0.0f32),
        (ox - gap, oy - gap, 0.0f32, -1.0f32),
        (ox + gw + gap, oy - gap, 1.0f32, 0.0f32),
        (ox + gw + gap, oy - gap, 0.0f32, -1.0f32),
        (ox - gap, oy + gh + gap, -1.0f32, 0.0f32),
        (ox - gap, oy + gh + gap, 0.0f32, 1.0f32),
        (ox + gw + gap, oy + gh + gap, 1.0f32, 0.0f32),
        (ox + gw + gap, oy + gh + gap, 0.0f32, 1.0f32),
    ] {
        if dx != 0.0 {
            quad(window, origin, mx.min(mx + dx * len), my, len, 1.0, mark);
        } else {
            quad(window, origin, mx, my.min(my + dy * len), 1.0, len, mark);
        }
    }

    let max_x = ((bw - ox) / scale).min(fw as f32);
    let max_y = ((bh - oy) / scale).min(fh as f32);
    for y in 0..fh {
        if y as f32 >= max_y {
            break;
        }
        let mut x = 0usize;
        while x < fw {
            let idx = frame.pixels[y * fw + x] as usize;
            let color = frame.colors.get(idx).copied().unwrap_or(0);
            let mut len = 1usize;
            while x + len < fw
                && (frame.pixels[y * fw + x + len] as usize) == idx
                && ((x + len) as f32) < max_x
            {
                len += 1;
            }
            if (x as f32) < max_x {
                quad(
                    window,
                    origin,
                    ox + x as f32 * scale,
                    oy + y as f32 * scale,
                    len as f32 * scale,
                    scale,
                    color,
                );
            }
            x += len;
        }
    }
    // Crisp game border.
    for (x, y, w, h) in [
        (ox - 1.0, oy - 1.0, gw + 2.0, 1.0),
        (ox - 1.0, oy + gh, gw + 2.0, 1.0),
        (ox - 1.0, oy - 1.0, 1.0, gh + 2.0),
        (ox + gw, oy - 1.0, 1.0, gh + 2.0),
    ] {
        quad(window, origin, x, y, w, h, design::INK_LINE);
    }
    // Selected entity brackets (cel cyan registration marks).
    if let Some(key) = selected
        && let Some(overlay) = frame.overlays.iter().find(|o| o.key == key)
    {
        let pad = 2.0;
        let x0 = ox + (overlay.x - pad) * scale;
        let y0 = oy + (overlay.y - pad) * scale;
        let x1 = ox + (overlay.x + overlay.w.max(8.0) + pad) * scale;
        let y1 = oy + (overlay.y + overlay.h.max(8.0) + pad) * scale;
        let t = 2.0f32;
        let l = (10.0f32).min((x1 - x0) / 2.0);
        let color = design::MARKER;
        for (rx, ry, rw, rh) in [
            (x0, y0, l, t),
            (x0, y0, t, l.min((y1 - y0) / 2.0)),
            (x1 - l, y0, l, t),
            (x1 - t, y0, t, l.min((y1 - y0) / 2.0)),
            (x0, y1 - t, l, t),
            (x0, y1 - l.min((y1 - y0) / 2.0), t, l.min((y1 - y0) / 2.0)),
            (x1 - l, y1 - t, l, t),
            (
                x1 - t,
                y1 - l.min((y1 - y0) / 2.0),
                t,
                l.min((y1 - y0) / 2.0),
            ),
        ] {
            quad(window, origin, rx, ry, rw, rh, color);
        }
    }
    // Agent / human click ring in game coordinates.
    if let Some((cx, cy)) = click {
        let sx = ox + (cx as f32 + 0.5) * scale;
        let sy = oy + (cy as f32 + 0.5) * scale;
        let r = (8.0f32).max(scale * 3.0);
        let color = design::GOLD;
        for (rx, ry, rw, rh) in [
            (sx - r, sy - 1.0, r * 0.55, 2.0),
            (sx + r * 0.45, sy - 1.0, r * 0.55, 2.0),
            (sx - 1.0, sy - r, 2.0, r * 0.55),
            (sx - 1.0, sy + r * 0.45, 2.0, r * 0.55),
        ] {
            quad(window, origin, rx, ry, rw, rh, color);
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
