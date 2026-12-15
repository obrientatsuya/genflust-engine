//! Formulário do emissor (ENG-08-01-S01): vida, velocidade, gravidade, forma,
//! rotação, burst/contínuo e limites visíveis; validação única do VfxSession.
use gpui::{Context, IntoElement, ParentElement, Styled, div, rgb};
use juice::{EmitterSpec, Shape};

use super::design;
use super::vfx_emitter_limits::{emission_row, limits_form};
use super::vfx_inspector::action_btn;
use super::vfx_view::VfxView;
pub(super) fn emitter_form(
    index: usize,
    emitter: &EmitterSpec,
    cx: &mut Context<VfxView>,
) -> impl IntoElement {
    let shape = emitter.shape;
    let count = emitter.count;
    let gravity = emitter.gravity;
    let life = emitter.lifetime;
    let speed = emitter.speed;
    let rate = emitter.rate;
    let duration = emitter.duration;
    let continuous = emitter.continuous;
    let burst = emitter.burst;
    let loop_emission = emitter.loop_emission;
    let rotation = emitter.rotation;
    let spin = emitter.spin;
    let delay = emitter.delay;
    let shapes: Vec<Shape> = Shape::all().to_vec();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_2()
        .rounded_md()
        .bg(rgb(design::SURFACE))
        .border_1()
        .border_color(rgb(design::BORDER))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(div().text_xs().text_color(rgb(design::TEXT)).child(format!(
                    "#{index} {}{}",
                    shape.label(),
                    if continuous { " contínuo" } else { " burst" }
                )))
                .child(action_btn(
                    ("emitter-rm", index),
                    "remover",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.remove_emitter(index);
                        this.attempt(r);
                    },
                )),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .child(action_btn(
                    ("emitter-shape", index),
                    "forma ▸",
                    design::ButtonKind::Secondary,
                    cx,
                    move |this| {
                        let pos = shapes.iter().position(|s| *s == shape).unwrap_or(0);
                        let next = shapes[(pos + 1) % shapes.len()];
                        let r = this.session.set_emitter_shape(index, next);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("emitter-count-", index),
                    "count -",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let next = count.saturating_sub(4).max(1);
                        let r = this.session.set_emitter_count(index, next);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("emitter-count+", index),
                    "count +",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this
                            .session
                            .set_emitter_count(index, count.saturating_add(4));
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("emitter-burst", index),
                    "burst",
                    if burst {
                        design::ButtonKind::Primary
                    } else {
                        design::ButtonKind::Ghost
                    },
                    cx,
                    move |this| {
                        let r = this.session.set_emitter_emission(
                            index,
                            !burst,
                            continuous,
                            rate,
                            duration,
                            loop_emission,
                        );
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("emitter-cont", index),
                    "contínuo",
                    if continuous {
                        design::ButtonKind::Primary
                    } else {
                        design::ButtonKind::Ghost
                    },
                    cx,
                    move |this| {
                        let r = this.session.set_emitter_emission(
                            index,
                            burst,
                            !continuous,
                            rate.max(12.0),
                            duration,
                            loop_emission,
                        );
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("emitter-loop", index),
                    "loop",
                    if loop_emission {
                        design::ButtonKind::Primary
                    } else {
                        design::ButtonKind::Ghost
                    },
                    cx,
                    move |this| {
                        let r = this.session.set_emitter_emission(
                            index,
                            burst,
                            continuous,
                            rate,
                            duration,
                            !loop_emission,
                        );
                        this.attempt(r);
                    },
                )),
        )
        .child(emission_row(index, delay, cx))
        .child(limits_form(index, life, speed, gravity, rotation, spin, cx))
}
