//! VFX widgets: deterministic filmstrip and sampled life-curve canvas.
use editor_core::{CurveProperty, VfxSession};
use gpui::{Bounds, IntoElement, ParentElement, Styled, Window, canvas, div, px, rgb};
use juice::VfxPreviewSim;

use super::design;
use super::vfx_preview::{palette_colors, quad};

pub(super) fn filmstrip(session: &VfxSession) -> impl IntoElement {
    let frames = filmstrip_frames(session);
    let palette = palette_colors(session);
    let cells = frames.into_iter().map(move |(tick, frame)| {
        let particles = frame.particles.clone();
        let palette_copy = palette;
        let mini = canvas(
            |_bounds: Bounds<gpui::Pixels>, _window: &mut Window, _cx: &mut gpui::App| {},
            move |bounds: Bounds<gpui::Pixels>, (), window: &mut Window, _cx: &mut gpui::App| {
                let origin = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                quad(window, origin, 0.0, 0.0, 96.0, 54.0, 0x090C15);
                for p in &particles {
                    if p.alpha <= 0.05 {
                        continue;
                    }
                    let side = (p.size * 0.55).max(1.0);
                    let color = palette_copy[(p.color.min(31)) as usize];
                    quad(
                        window,
                        origin,
                        p.x * 0.3 - side / 2.0,
                        p.y * 0.3 - side / 2.0,
                        side,
                        side,
                        color,
                    );
                }
            },
        )
        .w(px(96.))
        .h(px(54.));
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .child(
                div()
                    .rounded_sm()
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(design::BORDER_STRONG))
                    .child(mini),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(design::TEXT_FAINT))
                    .child(format!("tick {tick}")),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(design::section_header(
            "Deterministic filmstrip",
            Some("same seed/effect → same frames · no ghost in export".into()),
        ))
        .child(div().flex().flex_row().gap_2().flex_wrap().children(cells))
}

fn filmstrip_frames(session: &VfxSession) -> Vec<(u64, juice::PreviewFrame)> {
    let mut sim = VfxPreviewSim::new(session.doc.clone(), (160.0, 90.0));
    let _ = sim.trigger();
    let mut frames = Vec::new();
    let mut tick = 0u64;
    let mut frame = sim.frame();
    frames.push((tick, frame.clone()));
    for _ in 0..18 {
        frame = sim.step(1.0 / 60.0);
        tick += 1;
        if tick.is_multiple_of(3) {
            frames.push((tick, frame.clone()));
        }
    }
    frames
}

pub(super) fn curve_canvas(session: &VfxSession, property: CurveProperty) -> impl IntoElement {
    let curve = session.curve(property).clone();
    let (min, max) = property.range();
    canvas(
        |_bounds: Bounds<gpui::Pixels>, _window: &mut Window, _cx: &mut gpui::App| {},
        move |bounds: Bounds<gpui::Pixels>, (), window: &mut Window, _cx: &mut gpui::App| {
            let origin = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            let w = 240.0;
            let h = 64.0;
            quad(window, origin, 0.0, 0.0, w, h, 0x090C15);
            for i in 1..4 {
                let gy = h * i as f32 / 4.0;
                quad(window, origin, 0.0, gy, w, 1.0, 0x161D2F);
            }
            let range = (max - min).max(0.001);
            for i in 0..=48 {
                let t = i as f32 / 48.0;
                let value = curve.sample(t);
                let x = t * (w - 4.0) + 2.0;
                let y = h - 2.0 - ((value - min) / range).clamp(0.0, 1.0) * (h - 4.0);
                quad(window, origin, x - 1.0, y - 1.0, 2.0, 2.0, design::CYAN);
            }
            for key in &curve.keys {
                let x = key.t * (w - 4.0) + 2.0;
                let y = h - 2.0 - ((key.value - min) / range).clamp(0.0, 1.0) * (h - 4.0);
                quad(window, origin, x - 2.0, y - 2.0, 4.0, 4.0, design::PINK);
            }
        },
    )
    .w(px(240.))
    .h(px(64.))
}
