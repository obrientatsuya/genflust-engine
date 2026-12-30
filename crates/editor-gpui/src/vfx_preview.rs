//! VFX live preview: dark stage (only dark surface in the editor, so the
//! particle palette reads truthfully), transport controls and stats.
use editor_core::VfxSession;
use gpui::{
    Bounds, Context, IntoElement, ParentElement, Styled, Window, canvas, div, fill, point,
    prelude::*, px, rgb, size,
};

use super::design;
use super::vfx_view::VfxView;
use crate::design_copy as copy;

pub(super) fn preview_area(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let frame = view.session.preview_frame();
    let cost = view.session.preview_cost();
    let palette = palette_colors(&view.session);
    let particles = frame.particles.clone();
    let flash = frame.flash.as_ref().map(|f| f.color);
    let shake = frame.shake.as_ref().map(|s| s.amp);
    let playing = view.session.preview_loop();
    let summary = format!(
        "{:.2}s | {} {}/{} | {} {}/{} | {} {}",
        view.session.preview_duration(),
        copy::PARTICLES,
        cost.particles,
        cost.particle_capacity,
        copy::EMITTERS,
        cost.active,
        cost.capacity,
        copy::DROPPED,
        cost.dropped
    );
    let domain = view
        .session
        .screen_domain()
        .map(|d| d.label())
        .unwrap_or(copy::NO_DOMAIN);
    let usage = cost.particles as f32 / cost.particle_capacity.max(1) as f32;
    let usage_tone = if cost.saturated() {
        design::Tone::Warn
    } else {
        design::Tone::Ok
    };
    let surface = canvas(
        |_bounds: Bounds<gpui::Pixels>, _window: &mut Window, _cx: &mut gpui::App| {},
        move |bounds: Bounds<gpui::Pixels>, (), window: &mut Window, _cx: &mut gpui::App| {
            let origin = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            let bw = f32::from(bounds.size.width).max(1.0);
            let bh = f32::from(bounds.size.height).max(1.0);
            quad(window, origin, 0.0, 0.0, bw, bh, design::INK_DEEP);
            // Editor camera: 120x67.5 around the effect origin, nearest pixels.
            let scale = (bw / 120.0).min(bh / 67.5);
            let cx = bw / 2.0;
            let cy = bh / 2.0;
            quad(window, origin, cx - 4.0, cy, 8.0, 1.0, design::INK_FAINT);
            quad(window, origin, cx, cy - 4.0, 1.0, 8.0, design::INK_FAINT);
            let sx = if shake.is_some() { 2.5 } else { 0.0 };
            for p in &particles {
                let color = palette[(p.color.min(31)) as usize];
                let side = (p.size * scale).max(3.0);
                quad(
                    window,
                    origin,
                    cx + (p.x - 160.0) * scale + sx - side / 2.0,
                    cy + (p.y - 90.0) * scale - side / 2.0,
                    side,
                    side,
                    color,
                );
            }
            if let Some(color) = flash {
                let c = palette[(color.min(31)) as usize];
                quad(window, origin, 0.0, 0.0, bw, 3.0, c);
                quad(window, origin, 0.0, bh - 3.0, bw, 3.0, c);
            }
            if shake.is_some() {
                quad(window, origin, 0.0, 0.0, bw, 2.0, design::WARN);
                quad(window, origin, 0.0, bh - 2.0, bw, 2.0, design::WARN);
            }
        },
    )
    .w_full()
    .h(px(300.))
    .overflow_hidden()
    .border_1()
    .border_color(rgb(design::INK_DEEP));

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .flex_wrap()
                .gap_2()
                .child(
                    design::button("vfx-trigger", "Fire", design::ButtonKind::Primary).on_click(
                        cx.listener(|this: &mut VfxView, _, _, cx| {
                            this.trigger_preview();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    design::button("vfx-step", "Step", design::ButtonKind::Secondary).on_click(
                        cx.listener(|this: &mut VfxView, _, _, cx| {
                            this.step_preview();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    design::button("vfx-reset", "Reset", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this: &mut VfxView, _, _, cx| {
                            this.reset_preview();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    design::button(
                        "vfx-loop",
                        format!(
                            "{} {}",
                            copy::LOOP,
                            if playing { copy::ON } else { copy::OFF }
                        ),
                        if playing {
                            design::ButtonKind::Secondary
                        } else {
                            design::ButtonKind::Ghost
                        },
                    )
                    .on_click(cx.listener(|this: &mut VfxView, _, _, cx| {
                        let next = !this.session.preview_loop();
                        this.set_preview_loop(next);
                        cx.notify();
                    })),
                )
                .child(design::tag(
                    format!("{}: {domain}", copy::DOMAIN),
                    design::Tone::Neutral,
                ))
                .child(design::tag(copy::FIXED_SEED, design::Tone::Neutral)),
        )
        .child(
            div()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(design::TEXT_MUTED))
                .child(summary),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap_4()
                .items_start()
                .w_full()
                .child(div().flex_1().min_w(px(0.)).child(surface))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .w(px(170.))
                        .flex_shrink_0()
                        .child(design::section_header("Stats", None))
                        .child(design::field_row(
                            "particles",
                            format!("{}", cost.particles),
                            usage_tone,
                        ))
                        .child(design::meter(usage, usage_tone))
                        .child(design::field_row(
                            "limit",
                            format!("{}/{}", cost.particles, cost.particle_capacity),
                            design::Tone::Neutral,
                        ))
                        .child(design::field_row(
                            "dropped",
                            cost.dropped.to_string(),
                            if cost.dropped > 0 {
                                design::Tone::Err
                            } else {
                                design::Tone::Neutral
                            },
                        ))
                        .child(design::field_row(
                            "sound",
                            if view.session.doc.sounds.is_empty() {
                                "none".into()
                            } else {
                                format!("{} {}", view.session.doc.sounds.len(), copy::CUES)
                            },
                            design::Tone::Neutral,
                        )),
                ),
        )
        .child(super::vfx_widgets::filmstrip(&view.session))
}

pub(super) fn palette_colors(session: &VfxSession) -> [u32; 32] {
    let mut colors = [0u32; 32];
    for (i, slot) in colors.iter_mut().enumerate() {
        let c = session.palette.rgba(i as u8);
        *slot = (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b);
    }
    colors
}

pub(super) fn quad(
    window: &mut Window,
    origin: (f32, f32),
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: u32,
) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let bounds = Bounds::new(
        point(px(origin.0 + x), px(origin.1 + y)),
        size(px(w), px(h)),
    );
    window.paint_quad(fill(bounds, rgb(color)));
}
