//! VFX live preview: runtime-identical particle canvas, transport controls,
//! at-a-glance meters and deterministic filmstrip.
use editor_core::VfxSession;
use gpui::{
    Bounds, Context, IntoElement, ParentElement, Styled, Window, canvas, div, fill, point,
    prelude::*, px, rgb, size,
};

use super::design;
use super::vfx_view::VfxView;

pub(super) fn preview_area(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let frame = view.session.preview_frame();
    let cost = view.session.preview_cost();
    let palette = palette_colors(&view.session);
    let particles = frame.particles.clone();
    let flash = frame.flash.as_ref().map(|f| f.color);
    let shake = frame.shake.as_ref().map(|s| s.amp);
    let playing = view.session.preview_loop();
    let summary = format!(
        "t={:.2}s · particles {}/{} · active emitters {}/{} · dropped {}",
        view.session.preview_duration(),
        cost.particles,
        cost.particle_capacity,
        cost.active,
        cost.capacity,
        cost.dropped
    );
    let domain = view
        .session
        .screen_domain()
        .map(|d| d.label())
        .unwrap_or("no screen");
    let usage = cost.particles as f32 / cost.particle_capacity.max(1) as f32;
    let usage_color = if cost.saturated() {
        design::WARN
    } else {
        design::OK
    };
    let surface = canvas(
        |_bounds: Bounds<gpui::Pixels>, _window: &mut Window, _cx: &mut gpui::App| {},
        move |bounds: Bounds<gpui::Pixels>, (), window: &mut Window, _cx: &mut gpui::App| {
            let origin = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            let bw = f32::from(bounds.size.width).max(1.0);
            let bh = f32::from(bounds.size.height).max(1.0);
            quad(window, origin, 0.0, 0.0, bw, bh, 0x090C15);
            // Subtle cyber-grid.
            let mut x = 0.0;
            while x < bw {
                quad(window, origin, x, 0.0, 1.0, bh, 0x121A2C);
                x += 28.0;
            }
            let mut y = 0.0;
            while y < bh {
                quad(window, origin, 0.0, y, bw, 1.0, 0x121A2C);
                y += 28.0;
            }
            let scale = (bw / 160.0).min(bh / 90.0);
            let ox = (bw - 160.0 * scale) / 2.0;
            let oy = (bh - 90.0 * scale) / 2.0;
            // Origin marker.
            quad(
                window,
                origin,
                ox + 160.0 * scale / 2.0 - 3.0,
                oy + 90.0 * scale / 2.0 - 3.0,
                6.0,
                6.0,
                design::CYAN,
            );
            let sx = if shake.is_some() { 2.5 } else { 0.0 };
            for p in &particles {
                if p.alpha <= 0.05 {
                    continue;
                }
                let color = palette[(p.color.min(31)) as usize];
                let side = (p.size * scale).max(2.0);
                quad(
                    window,
                    origin,
                    ox + p.x * scale + sx - side / 2.0,
                    oy + p.y * scale - side / 2.0,
                    side,
                    side,
                    color,
                );
            }
            if let Some(color) = flash {
                // Frame-only flash tint so particles stay readable.
                let c = palette[(color.min(31)) as usize];
                quad(window, origin, 0.0, 0.0, bw, 3.0, c);
                quad(window, origin, 0.0, bh - 3.0, bw, 3.0, c);
            }
            if shake.is_some() {
                quad(window, origin, 0.0, 0.0, bw, 3.0, design::PINK);
                quad(window, origin, 0.0, bh - 3.0, bw, 3.0, design::PINK);
            }
            quad(window, origin, 0.0, 0.0, bw, 1.0, design::BORDER_STRONG);
            quad(
                window,
                origin,
                0.0,
                bh - 1.0,
                bw,
                1.0,
                design::BORDER_STRONG,
            );
            quad(window, origin, 0.0, 0.0, 1.0, bh, design::BORDER_STRONG);
            quad(
                window,
                origin,
                bw - 1.0,
                0.0,
                1.0,
                bh,
                design::BORDER_STRONG,
            );
        },
    )
    .w_full()
    .h(px(280.));

    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .flex_wrap()
                .gap_2()
                .child(
                    design::button("vfx-trigger", "▶ Fire", design::ButtonKind::Primary).on_click(
                        cx.listener(|this: &mut VfxView, _, _, cx| {
                            this.trigger_preview();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    design::button("vfx-step", "+ step", design::ButtonKind::Secondary).on_click(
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
                        if playing { "Loop: ON" } else { "Loop: OFF" },
                        if playing {
                            design::ButtonKind::Secondary
                        } else {
                            design::ButtonKind::Ghost
                        },
                    )
                    .on_click(cx.listener(|this: &mut VfxView, _, _, cx| {
                        let next = !this.session.preview_loop();
                        this.session.set_preview_loop(next);
                        cx.notify();
                    })),
                )
                .child(design::badge(format!("domain: {domain}"), design::CYAN))
                .child(design::badge("deterministic seed", design::TEXT_MUTED)),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(design::TEXT_MUTED))
                        .child(summary),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(design::LIME))
                        .child("● LIVE"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap_3()
                .items_start()
                .w_full()
                .child(div().flex_1().min_w(px(0.)).child(surface))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .w(px(158.))
                        .flex_shrink_0()
                        .child(design::section_header("At a glance", None))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .p_2()
                                .rounded_md()
                                .bg(rgb(design::PANEL))
                                .border_1()
                                .border_color(rgb(design::BORDER))
                                .child(design::field_row(
                                    "particles",
                                    format!("{} active", cost.particles),
                                    usage_color,
                                ))
                                .child(design::meter(usage, usage_color))
                                .child(design::field_row(
                                    "limit",
                                    format!("{}/{}", cost.particles, cost.particle_capacity),
                                    design::TEXT,
                                ))
                                .child(design::field_row(
                                    "dropped",
                                    cost.dropped.to_string(),
                                    if cost.dropped > 0 {
                                        design::ERR
                                    } else {
                                        design::OK
                                    },
                                ))
                                .child(design::field_row(
                                    "sound",
                                    if view.session.doc.sounds.is_empty() {
                                        "no sound".into()
                                    } else {
                                        format!("{} sound(s)", view.session.doc.sounds.len())
                                    },
                                    design::TEXT_MUTED,
                                )),
                        ),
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
