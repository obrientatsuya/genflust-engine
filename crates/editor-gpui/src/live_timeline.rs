//! Live View timeline: ASCII tick ruler with glyph-encoded event cells (state
//! by pixel glyph, never colour alone), click/drag selection and detail line.
use gpui::{
    Bounds, Context, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement,
    Pixels, Styled, Window, canvas, div, fill, point, prelude::*, px, rgb, size,
};

use super::design::{self, Tone};
use super::live_feed_row::tone_of;
use super::live_view::LiveView;
use crate::design_copy as copy;

pub(super) fn panel(view: &LiveView, cx: &mut Context<LiveView>) -> impl IntoElement {
    let actions = view.actions.clone();
    let selected = view.selected_action;
    let geom = view.timeline_geom.clone();
    let tones: Vec<Tone> = actions.iter().map(tone_of).collect();
    let surface = canvas(
        move |bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut gpui::App| {
            let left = f32::from(bounds.origin.x) + 8.0;
            let width = (f32::from(bounds.size.width) - 16.0).max(1.0);
            geom.set((left, width));
        },
        move |bounds: Bounds<Pixels>, (), window: &mut Window, _cx: &mut gpui::App| {
            paint(bounds, window, &tones, selected);
        },
    )
    .size_full();
    let n = actions.len();
    let detail = selected.and_then(|i| actions.get(i));
    let detail_block = match detail {
        Some(action) => div()
            .text_xs()
            .font_family(design::font_mono())
            .text_color(rgb(design::TEXT_MUTED))
            .truncate()
            .child(format!(
                "{} {} | {} / {} | {}",
                crate::design_copy::TICK,
                action.tick,
                action.verb(),
                if action.target.is_empty() {
                    "-"
                } else {
                    action.target.as_str()
                },
                if action.detail.is_empty() {
                    "-"
                } else {
                    action.detail.as_str()
                }
            )),
        None => div()
            .text_xs()
            .font_family(design::font_mono())
            .text_color(rgb(design::TEXT_MUTED))
            .child(format!("{} {}", copy::STAMP_INFO, copy::NO_TICK)),
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .p_2()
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
                .child(design::section_header(copy::TIMELINE, None))
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_FAINT))
                        .child(format!(
                            "{n} {} | {}",
                            crate::design_copy::EVENTS,
                            crate::design_copy::DRAG
                        )),
                ),
        )
        .child(
            div()
                .id("live-timeline")
                .h(px(46.))
                .w_full()
                .overflow_hidden()
                .border_1()
                .border_color(rgb(design::BORDER))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this: &mut LiveView, event: &MouseDownEvent, _, cx| {
                        this.timeline_drag = true;
                        this.select_timeline_at(f32::from(event.position.x), cx);
                    }),
                )
                .on_mouse_move(
                    cx.listener(|this: &mut LiveView, event: &MouseMoveEvent, _, cx| {
                        if this.timeline_drag && event.pressed_button == Some(MouseButton::Left) {
                            this.select_timeline_at(f32::from(event.position.x), cx);
                        }
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this: &mut LiveView, _, _, _| {
                        this.timeline_drag = false;
                    }),
                )
                .child(surface),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .w_full()
                .px_2()
                .py(px(3.))
                .bg(rgb(design::SURFACE))
                .border_1()
                .border_color(rgb(design::BORDER))
                .child(detail_block),
        )
}

impl LiveView {
    fn select_timeline_at(&mut self, x: f32, cx: &mut Context<Self>) {
        let n = self.actions.len();
        if n == 0 {
            return;
        }
        let (left, width) = self.timeline_geom.get();
        let ratio = ((x - left) / width.max(1.0)).clamp(0.0, 1.0);
        let index = if n == 1 {
            0
        } else {
            (ratio * (n - 1) as f32).round() as usize
        };
        let index = index.min(n - 1);
        self.selected_action = Some(index);
        if let Some(action) = self.actions.get(index)
            && action.kind == "window_click"
            && let (Some(px), Some(py)) = (action.x, action.y)
            && (action.window.is_empty() || action.window == "game")
        {
            self.click_mark = Some((px, py));
            self.click_age = 0;
        }
        cx.notify();
    }
}

/// 5x5 pixel glyph per state: `+` ok, `x` error, `!` warn, `i` info,
/// `~` change, square outline for neutral.
fn glyph_pattern(tone: Tone) -> [&'static str; 5] {
    match tone {
        Tone::Ok => ["..X..", "..X..", "XXXXX", "..X..", "..X.."],
        Tone::Err => ["X...X", ".X.X.", "..X..", ".X.X.", "X...X"],
        Tone::Warn => ["..X..", "..X..", "..X..", ".....", "..X.."],
        Tone::Info => ["..X..", ".....", ".XX..", "..X..", ".XXX."],
        Tone::Change => [".....", ".XX.X", "X.XX.", ".....", "....."],
        Tone::Neutral => ["XXXXX", "X...X", "X...X", "X...X", "XXXXX"],
    }
}

fn paint(bounds: Bounds<Pixels>, window: &mut Window, tones: &[Tone], selected: Option<usize>) {
    let origin = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let w = f32::from(bounds.size.width).max(1.0);
    let h = f32::from(bounds.size.height).max(1.0);
    quad(window, origin, 0.0, 0.0, w, h, design::SURFACE);
    let left = 8.0f32;
    let track = (w - 16.0).max(1.0);
    let mid = (h - 12.0) / 2.0;
    // ASCII ruler ticks along the bottom edge.
    let mut x = 0.0f32;
    while x <= track + 0.01 {
        let major = (x as i32) % 48 == 0;
        let th = if major { 8.0 } else { 4.0 };
        quad(
            window,
            origin,
            left + x,
            h - th - 3.0,
            1.0,
            th,
            if major {
                design::BORDER_STRONG
            } else {
                design::BORDER
            },
        );
        x += 12.0;
    }
    // Centre guide line.
    quad(window, origin, left, mid, track, 1.0, design::BORDER_STRONG);
    let n = tones.len();
    if n == 0 {
        quad(
            window,
            origin,
            left,
            mid - 3.0,
            5.0,
            7.0,
            design::BORDER_STRONG,
        );
        return;
    }
    for (i, tone) in tones.iter().enumerate() {
        let ex = if n == 1 {
            left + track / 2.0
        } else {
            left + track * (i as f32 / (n - 1) as f32)
        };
        let is_sel = selected == Some(i);
        if is_sel {
            // Selected cell: inverted ink frame with a vellum inner.
            quad(
                window,
                origin,
                ex - 9.0,
                mid - 9.0,
                18.0,
                18.0,
                design::ACCENT,
            );
            quad(
                window,
                origin,
                ex - 8.0,
                mid - 8.0,
                16.0,
                16.0,
                design::PANEL,
            );
        }
        draw_glyph(window, origin, ex, mid, *tone, 2.0);
        // Matching tick stamp under each event.
        quad(
            window,
            origin,
            ex - 2.0,
            h - 6.0,
            4.0,
            4.0,
            if is_sel { design::ACCENT } else { design::TEXT },
        );
    }
}

fn draw_glyph(window: &mut Window, origin: (f32, f32), cx: f32, cy: f32, tone: Tone, cell: f32) {
    let rows = glyph_pattern(tone);
    let half = cell * 2.5;
    for (row, line) in rows.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == 'X' {
                let x = cx - half + col as f32 * cell;
                let y = cy - half + row as f32 * cell;
                quad(window, origin, x, y, cell, cell, design::TEXT);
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
