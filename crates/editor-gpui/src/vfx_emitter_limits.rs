//! Controles de emissão contínua e limites do emissor (ENG-08-01-S01),
//! separados de vfx_emitter_form.rs para manter R1.
use super::design;
use super::vfx_inspector::{action_btn, row};
use super::vfx_view::VfxView;
use gpui::{Context, IntoElement, ParentElement, Styled, div};

pub(super) fn emission_row(
    index: usize,
    delay: f32,
    cx: &mut Context<VfxView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap_1()
        .child(action_btn(
            ("emission-rate-", index),
            "rate -",
            design::ButtonKind::Ghost,
            cx,
            move |this| {
                let r = this
                    .session
                    .update_emitter(index, "rate", |e| e.rate = (e.rate - 4.0).max(0.1));
                this.attempt(r);
            },
        ))
        .child(action_btn(
            ("emission-rate+", index),
            "rate +",
            design::ButtonKind::Ghost,
            cx,
            move |this| {
                let r = this
                    .session
                    .update_emitter(index, "rate", |e| e.rate += 4.0);
                this.attempt(r);
            },
        ))
        .child(action_btn(
            ("emission-dur-", index),
            "dur -",
            design::ButtonKind::Ghost,
            cx,
            move |this| {
                let r = this
                    .session
                    .update_emitter(index, "dur", |e| e.duration = (e.duration - 0.1).max(0.05));
                this.attempt(r);
            },
        ))
        .child(action_btn(
            ("emission-dur+", index),
            "dur +",
            design::ButtonKind::Ghost,
            cx,
            move |this| {
                let r = this
                    .session
                    .update_emitter(index, "dur", |e| e.duration += 0.1);
                this.attempt(r);
            },
        ))
        .child(action_btn(
            ("emission-delay-", index),
            "delay -",
            design::ButtonKind::Ghost,
            cx,
            move |this| {
                let r = this
                    .session
                    .set_emitter_delay(index, (delay - 0.05).max(0.0));
                this.attempt(r);
            },
        ))
        .child(action_btn(
            ("emission-delay+", index),
            "delay +",
            design::ButtonKind::Ghost,
            cx,
            move |this| {
                let r = this.session.set_emitter_delay(index, delay + 0.05);
                this.attempt(r);
            },
        ))
}

pub(super) fn limits_form(
    index: usize,
    life: [f32; 2],
    speed: [f32; 2],
    gravity: f32,
    rotation: [f32; 2],
    spin: [f32; 2],
    cx: &mut Context<VfxView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(row(
            "vida / vel / grav",
            format!(
                "{:.2}-{:.2}s · {:.0}-{:.0} · {:.0}",
                life[0], life[1], speed[0], speed[1], gravity
            ),
            design::TEXT,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .child(action_btn(
                    ("gravity-", index),
                    "grav -",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_emitter_gravity(index, gravity - 20.0);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("gravity+", index),
                    "grav +",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_emitter_gravity(index, gravity + 20.0);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("life-", index),
                    "vida -",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_emitter_lifetime(
                            index,
                            (life[0] - 0.05).max(0.02),
                            (life[1] - 0.05).max(0.02),
                        );
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("life+", index),
                    "vida +",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_emitter_lifetime(
                            index,
                            life[0] + 0.05,
                            life[1] + 0.05,
                        );
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("speed-", index),
                    "vel -",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_emitter_speed(
                            index,
                            (speed[0] - 4.0).max(0.0),
                            (speed[1] - 4.0).max(0.0),
                        );
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("speed+", index),
                    "vel +",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r =
                            this.session
                                .set_emitter_speed(index, speed[0] + 4.0, speed[1] + 4.0);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("rot+", index),
                    "spin +",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_emitter_rotation(
                            index,
                            rotation,
                            [spin[0] - 15.0, spin[1] + 15.0],
                        );
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("texture", index),
                    "textura",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let next = if this.session.doc.emitters[index].texture.is_some() {
                            None
                        } else {
                            Some("particle".to_string())
                        };
                        let r = this.session.set_emitter_texture(index, next);
                        this.attempt(r);
                    },
                )),
        )
}
