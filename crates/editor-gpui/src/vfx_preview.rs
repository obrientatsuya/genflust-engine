//! Preview visual do editor de VFX (ENG-08-01/02): canvas de partículas com o
//! mesmo `Juice` do runtime, filmstrip determinístico e widget de curva.
use editor_core::VfxSession;
use gpui::{
    Bounds, Context, IntoElement, ParentElement, Styled, Window, canvas, div, fill, point,
    prelude::*, px, rgb, size,
};

use super::design;
use super::vfx_view::VfxView;
use super::vfx_widgets::filmstrip;

pub(super) fn preview_area(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let frame = view.session.preview_frame();
    let cost = view.session.preview_cost();
    let palette = palette_colors(&view.session);
    let particles = frame.particles.clone();
    let flash = frame.flash.as_ref().map(|f| f.color);
    let shake = frame.shake.as_ref().map(|s| s.amp);
    let playing = view.session.preview_loop();
    let summary = format!(
        "t={:.2}s · partículas {}/{} · emissores ativos {}/{} · descartadas {}",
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
        .unwrap_or("sem screen");
    let surface = canvas(
        |_bounds: Bounds<gpui::Pixels>, _window: &mut Window, _cx: &mut gpui::App| {},
        move |bounds: Bounds<gpui::Pixels>, (), window: &mut Window, _cx: &mut gpui::App| {
            let origin = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            let w = 640.0f32;
            let h = 360.0f32;
            quad(window, origin, 0.0, 0.0, w, h, design::BG);
            // Grid sutil (overlay de UI, nunca confundido com pixels do efeito).
            for i in (0..=16).step_by(2) {
                let x = i as f32 * 40.0;
                quad(window, origin, x, 0.0, 1.0, h, design::SURFACE);
            }
            for i in (0..=9).step_by(2) {
                let y = i as f32 * 40.0;
                quad(window, origin, 0.0, y, w, 1.0, design::SURFACE);
            }
            // Origem do disparo (160,90) em escala 2x.
            quad(window, origin, 318.0, 178.0, 4.0, 4.0, design::TEXT_FAINT);
            let sx = if shake.is_some() { 2.0 } else { 0.0 };
            for p in &particles {
                if p.alpha <= 0.05 {
                    continue;
                }
                let color = palette[(p.color.min(31)) as usize];
                let side = (p.size * 2.0).max(2.0);
                quad(
                    window,
                    origin,
                    p.x * 2.0 + sx - side / 2.0,
                    p.y * 2.0 - side / 2.0,
                    side,
                    side,
                    color,
                );
            }
            if let Some(color) = flash {
                let c = palette[(color.min(31)) as usize];
                quad(window, origin, 0.0, 0.0, w, h, c);
            }
            if shake.is_some() {
                quad(window, origin, 0.0, 0.0, w, 2.0, design::WARN);
                quad(window, origin, 0.0, h - 2.0, w, 2.0, design::WARN);
            }
        },
    )
    .w(px(640.))
    .h(px(360.));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    design::button("vfx-trigger", "▶ Disparar", design::ButtonKind::Primary)
                        .on_click(cx.listener(|this: &mut VfxView, _, _, cx| {
                            this.trigger_preview();
                            cx.notify();
                        })),
                )
                .child(
                    design::button("vfx-step", "+ passo", design::ButtonKind::Secondary).on_click(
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
                        if playing { "Loop: on" } else { "Loop: off" },
                        if playing {
                            design::ButtonKind::Primary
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
                .child(design::badge(format!("domínio: {domain}"), design::INFO))
                .child(design::badge("seed determinística", design::TEXT_MUTED)),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(design::TEXT_MUTED))
                .child(summary),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap_3()
                .items_start()
                .child(
                    div()
                        .rounded_md()
                        .overflow_hidden()
                        .border_1()
                        .border_color(rgb(design::BORDER))
                        .child(surface),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .w(px(180.))
                        .child(design::section_header("Como ler", None))
                        .child(design::field_row(
                            "partículas",
                            format!("{} ativas", cost.particles),
                            if cost.saturated() {
                                design::WARN
                            } else {
                                design::OK
                            },
                        ))
                        .child(design::field_row(
                            "limite",
                            format!("{}/{}", cost.particles, cost.particle_capacity),
                            design::TEXT,
                        ))
                        .child(design::field_row(
                            "descarte",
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
                                "sem som".into()
                            } else {
                                format!("{} som(ns)", view.session.doc.sounds.len())
                            },
                            design::TEXT_MUTED,
                        )),
                ),
        )
        .child(filmstrip(&view.session))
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
