//! Extra VFX inspector sections: screen effects, tween/easing and sound/seed.
use gpui::{Context, IntoElement, ParentElement, Styled, div, rgb};
use juice::{ScreenKind, TweenSpec};

use super::design;
use super::vfx_inspector::{action_btn, row};
use super::vfx_view::VfxView;

pub(super) fn extra_sections(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let session = &view.session;
    let mut panel = div().flex().flex_col().gap_2();

    // Screen effects
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        "Screen effect",
        Some("presentation vs simulation".into()),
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
                    "type ->",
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
                    "amp -",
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
                    "amp +",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_screen_amplitude(screen.amplitude + 0.5);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    "screen-dur-",
                    "dur -",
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
                    "dur +",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.set_screen_duration(screen.duration + 0.05);
                        this.attempt(r);
                    },
                )),
        );
        panel = panel.child(row(
            "amplitude / duration",
            format!("{:.2} / {:.2}s", screen.amplitude, screen.duration),
            design::Tone::Neutral,
        ));
    } else {
        panel = panel.child(action_btn(
            "screen-add",
            "+ add screen effect",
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
        "Tween & easing",
        Some("target validated before preview".into()),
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
            format!("{property} -> {to:.1} in {duration:.2}s ({ease})"),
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
                    "property ->",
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
                    "ease ->",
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
                    "to +",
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
                    "allowed: {}",
                    juice::ALLOWED_TWEEN_PROPERTIES.join("|")
                )),
        );
    } else {
        panel = panel.child(action_btn(
            "tween-add",
            "+ tween",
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
        "Sound & seed",
        Some(format!("seed {}", session.doc.seed)),
    ));
    panel = panel.child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap_1()
            .child(action_btn(
                "sound-add",
                "+ sound",
                design::ButtonKind::Ghost,
                cx,
                |this| {
                    let r = this.session.add_sound(juice::SoundSpec::default());
                    this.attempt(r);
                },
            ))
            .child(action_btn(
                "sound-rm",
                "- sound",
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
                "seed +1",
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
