//! Emitter card: shape, count, burst/continuous/loop and emission controls.
use gpui::{Context, IntoElement, ParentElement, Styled, div, rgb};
use juice::{EmitterSpec, Shape};

use super::design;
use super::vfx_emitter_limits::{emission_row, limits_form};
use super::vfx_inspector::action_btn;
use super::vfx_view::VfxView;
use crate::design_copy as copy;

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
        .gap_2()
        .p_2()
        .bg(rgb(design::SURFACE))
        .border_1()
        .border_color(rgb(design::BORDER_STRONG))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(design::status_dot(design::Tone::Neutral))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(design::TEXT))
                                .child(format!(
                                    "#{index} {}{}",
                                    shape.label(),
                                    if continuous {
                                        copy::CONTINUOUS
                                    } else {
                                        copy::BURST
                                    }
                                )),
                        ),
                )
                .child(action_btn(
                    ("emitter-rm", index),
                    "remove",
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
                    format!("{} ->", copy::SHAPE),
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
                    format!("{} -", copy::COUNT),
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
                    format!("{} +", copy::COUNT),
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
                    "continuous",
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
        .child(emission_row(index, rate, duration, delay, cx))
        .child(limits_form(index, life, speed, gravity, rotation, spin, cx))
}
