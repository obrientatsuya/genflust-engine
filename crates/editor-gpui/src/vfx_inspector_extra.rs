//! Extra VFX inspector sections: screen effects, tween/easing and sound/seed.
use gpui::{Context, IntoElement, ParentElement, Styled, div, rgb};
use juice::{ScreenKind, TweenSpec};

use super::design;
use super::vfx_inspector::{action_btn, row};
use super::vfx_view::VfxView;
use crate::design_copy as copy;

pub(super) fn extra_sections(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let session = &view.session;
    let mut panel = div().flex().flex_col().gap_2();

    // Screen effects
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        copy::SCREEN_EFFECT,
        Some(copy::DOMAIN_META.into()),
    ));
    if let Some(screen) = session.doc.screen.clone() {
        let kind = screen.kind;
        let domain = screen.effective_domain();
        panel = panel.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_1()
                        .child(design::badge(kind.label(), design::Tone::Neutral))
                        .child(design::badge(
                            domain.label(),
                            if domain.label() == "simulation" {
                                design::Tone::Warn
                            } else {
                                design::Tone::Ok
                            },
                        )),
                )
                .child(action_btn(
                    "screen-disable",
                    "remove",
                    design::ButtonKind::Ghost,
                    cx,
                    |this| {
                        let r = this.session.set_screen(None);
                        this.attempt(r);
                    },
                )),
        );
        panel = panel.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .child(action_btn(
                    "screen-kind",
                    format!("{} ->", copy::TYPE),
                    design::ButtonKind::Secondary,
                    cx,
                    move |this| {
                        let list = ScreenKind::all();
                        let pos = list.iter().position(|k| *k == kind).unwrap_or(0);
                        let r = this.session.set_screen_kind(list[(pos + 1) % list.len()]);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    "screen-amp-",
                    format!("{} -", copy::AMP),
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this
                            .session
                            .set_screen_amplitude((screen.amplitude - 0.5).max(0.0));
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    "screen-amp+",
                    format!("{} +", copy::AMP),
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_screen_amplitude(screen.amplitude + 0.5);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    "screen-dur-",
                    format!("{} -", copy::DUR),
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this
                            .session
                            .set_screen_duration((screen.duration - 0.05).max(0.01));
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    "screen-dur+",
                    format!("{} +", copy::DUR),
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_screen_duration(screen.duration + 0.05);
                        this.attempt(r);
                    },
                )),
        );
        panel = panel.child(row(
            copy::AMPLITUDE_DURATION,
            format!("{:.2} / {:.2}s", screen.amplitude, screen.duration),
            design::Tone::Neutral,
        ));
    } else {
        panel = panel.child(action_btn(
            "screen-add",
            copy::ADD_SCREEN,
            design::ButtonKind::Ghost,
            cx,
            |this| {
                let r = this.session.set_screen(Some(juice::ScreenSpec::default()));
                this.attempt(r);
            },
        ));
    }

    // Tween / easing
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        copy::TWEEN_EASING,
        Some(copy::VALIDATED.into()),
    ));
    if let Some(tween) = session.doc.tween.clone() {
        let TweenSpec {
            property,
            to,
            duration,
            ease,
            ..
        } = tween;
        panel = panel.child(row(
            "target",
            format!("{property} -> {to:.1} {} {duration:.2}s ({ease})", copy::IN),
            design::Tone::Neutral,
        ));
        let props: Vec<&'static str> = juice::ALLOWED_TWEEN_PROPERTIES.to_vec();
        let eases: Vec<&'static str> = juice::SUPPORTED_EASINGS.to_vec();
        panel = panel.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .child(action_btn(
                    "tween-prop",
                    format!("{} ->", copy::PROPERTY),
                    design::ButtonKind::Secondary,
                    cx,
                    move |this| {
                        let pos = props.iter().position(|p| *p == property).unwrap_or(0);
                        let next = props[(pos + 1) % props.len()];
                        let r = this.session.set_tween_property(next);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    "tween-ease",
                    format!("{} ->", copy::EASE),
                    design::ButtonKind::Secondary,
                    cx,
                    move |this| {
                        let pos = eases.iter().position(|e| *e == ease).unwrap_or(0);
                        let next = eases[(pos + 1) % eases.len()];
                        let r = this.session.set_tween_ease(next);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    "tween-to+",
                    format!("{} +", copy::TO),
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_tween_to(to + 1.0);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    "tween-off",
                    "remove",
                    design::ButtonKind::Ghost,
                    cx,
                    |this| {
                        let r = this.session.set_tween(None);
                        this.attempt(r);
                    },
                )),
        );
        panel = panel.child(
            div()
                .text_xs()
                .text_color(rgb(design::TEXT_FAINT))
                .child(format!(
                    "{}: {}",
                    copy::ALLOWED,
                    juice::ALLOWED_TWEEN_PROPERTIES.join("|")
                )),
        );
    } else {
        panel = panel.child(action_btn(
            "tween-add",
            format!("+ {}", copy::TWEEN),
            design::ButtonKind::Ghost,
            cx,
            |this| {
                let r = this.session.set_tween(Some(TweenSpec::default()));
                this.attempt(r);
            },
        ));
    }

    // Sound and seed
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        copy::SOUND_SEED,
        Some(format!("{} {}", copy::SEED, session.doc.seed)),
    ));
    panel = panel.child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap_1()
            .child(action_btn(
                "sound-add",
                format!("+ {}", copy::SOUND),
                design::ButtonKind::Ghost,
                cx,
                |this| {
                    let r = this.session.add_sound(juice::SoundSpec::default());
                    this.attempt(r);
                },
            ))
            .child(action_btn(
                "sound-rm",
                format!("- {}", copy::SOUND),
                design::ButtonKind::Ghost,
                cx,
                |this| {
                    let n = this.session.doc.sounds.len();
                    let r = this.session.remove_sound(n.saturating_sub(1));
                    this.attempt(r);
                },
            ))
            .child(action_btn(
                "seed+",
                format!("{} +1", copy::SEED),
                design::ButtonKind::Ghost,
                cx,
                |this| {
                    let seed = this.session.doc.seed.wrapping_add(1);
                    let r = this.session.set_seed(seed);
                    this.attempt(r);
                },
            )),
    );
    panel
}
