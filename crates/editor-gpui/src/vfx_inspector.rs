//! VFX inspector: emitters, life curves/keyframes and palette-only gradient.
//! Every edit goes through `VfxSession` validation (E160) and history.
use editor_core::CurveProperty;
use gpui::{
    Context, Div, ElementId, FontWeight, IntoElement, ParentElement, Stateful, Styled, div,
    prelude::*, px, rgb,
};

use super::design;
use super::vfx_view::VfxView;
use crate::design_copy as copy;

pub(super) fn action_btn(
    id: impl Into<ElementId>,
    label: impl Into<String>,
    kind: design::ButtonKind,
    cx: &mut Context<VfxView>,
    f: impl Fn(&mut VfxView) + 'static,
) -> Stateful<Div> {
    design::button(id, label.into(), kind).on_click(cx.listener(move |this, _, _, cx| {
        f(this);
        cx.notify();
    }))
}

pub(super) fn row(label: &str, value: String, tone: design::Tone) -> Div {
    design::field_row(label, value, tone)
}

pub(super) fn inspector(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let session = &view.session;
    let mut panel = div().flex().flex_col().gap_3().w_full().flex_shrink_0();

    // Emitters
    panel = panel.child(design::section_header(
        "Emitter",
        Some(format!("{} {} 4", session.doc.emitters.len(), copy::OF)),
    ));
    panel = panel.child(action_btn(
        "emitter-add",
        format!("+ {}", copy::EMITTER),
        design::ButtonKind::Ghost,
        cx,
        |this| {
            let r = this.session.add_emitter();
            this.attempt(r.map(|_| ()));
        },
    ));
    for (index, emitter) in session.doc.emitters.iter().enumerate() {
        panel = panel.child(super::vfx_emitter_form::emitter_form(index, emitter, cx));
    }

    // Life curves
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        copy::LIFE_CURVES,
        Some(copy::NORMALIZED.into()),
    ));
    panel = panel.child(
        div().flex().flex_row().gap_1().children(
            [
                CurveProperty::Size,
                CurveProperty::Alpha,
                CurveProperty::Speed,
            ]
            .into_iter()
            .map(|prop| {
                let selected = view.selected_curve == prop;
                action_btn(
                    ("curve-tab", prop as usize),
                    prop.label(),
                    if selected {
                        design::ButtonKind::Primary
                    } else {
                        design::ButtonKind::Ghost
                    },
                    cx,
                    move |this| {
                        this.selected_curve = prop;
                        this.selected_key = 0;
                    },
                )
            }),
        ),
    );
    panel = panel.child(
        div()
            .flex()
            .flex_col()
            .gap_1()
            .items_start()
            .flex_shrink_0()
            .child(super::vfx_widgets::curve_canvas(
                session,
                view.selected_curve,
            ))
            .child({
                let (min, max) = session.curve_bounds(view.selected_curve, 64);
                let (lo, hi) = view.selected_curve.range();
                div()
                    .text_xs()
                    .text_color(rgb(design::TEXT_FAINT))
                    .child(format!(
                        "{} {min:.2} {} {max:.2} | {} {lo}..{hi}",
                        copy::MIN,
                        copy::MAX,
                        copy::RANGE
                    ))
            }),
    );
    let keys = &session.curve(view.selected_curve).keys;
    for (kindex, key) in keys.iter().enumerate() {
        let prop = view.selected_curve;
        let t = key.t;
        let v = key.value;
        let selected = view.selected_key == kindex;
        panel = panel.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .w_full()
                .p_1()
                .bg(rgb(if selected {
                    design::ELEVATED
                } else {
                    design::SURFACE
                }))
                .border_1()
                .border_color(rgb(if selected {
                    crate::design_state::selection_border()
                } else {
                    design::BORDER
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(design::TEXT))
                                .child(format!("#{kindex} t={t:.2} v={v:.2}")),
                        )
                        .child(action_btn(
                            ("k-pick", kindex),
                            "select",
                            design::ButtonKind::Ghost,
                            cx,
                            move |this| this.selected_key = kindex,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_1()
                        .child(action_btn(
                            ("k-tm", kindex),
                            "t-",
                            design::ButtonKind::Ghost,
                            cx,
                            move |this| {
                                let r = this.session.move_curve_key(
                                    prop,
                                    kindex,
                                    (t - 0.05).max(0.0),
                                    v,
                                );
                                this.attempt(r);
                            },
                        ))
                        .child(action_btn(
                            ("k-tp", kindex),
                            "t+",
                            design::ButtonKind::Ghost,
                            cx,
                            move |this| {
                                let r = this.session.move_curve_key(
                                    prop,
                                    kindex,
                                    (t + 0.05).min(1.0),
                                    v,
                                );
                                this.attempt(r);
                            },
                        ))
                        .child(action_btn(
                            ("k-vm", kindex),
                            "v-",
                            design::ButtonKind::Ghost,
                            cx,
                            move |this| {
                                let r = this.session.move_curve_key(prop, kindex, t, v - 0.1);
                                this.attempt(r);
                            },
                        ))
                        .child(action_btn(
                            ("k-vp", kindex),
                            "v+",
                            design::ButtonKind::Ghost,
                            cx,
                            move |this| {
                                let r = this.session.move_curve_key(prop, kindex, t, v + 0.1);
                                this.attempt(r);
                            },
                        ))
                        .child(action_btn(
                            ("k-rm", kindex),
                            "rm",
                            design::ButtonKind::Ghost,
                            cx,
                            move |this| {
                                let r = this.session.remove_curve_key(prop, kindex);
                                this.attempt(r);
                            },
                        )),
                ),
        );
    }
    let prop = view.selected_curve;
    let mid_value = session.curve(prop).sample(0.5);
    panel = panel.child(action_btn(
        "curve-add",
        format!("+ {} t=0.5", copy::KEY),
        design::ButtonKind::Ghost,
        cx,
        move |this| {
            let r = this.session.set_curve_key(prop, 0.5, mid_value, None, None);
            this.attempt(r.map(|_| ()));
        },
    ));

    panel = panel.child(super::vfx_gradient::gradient_section(view, cx));
    panel = panel.child(super::vfx_inspector_extra::extra_sections(view, cx));
    div()
        .id("vfx-inspector")
        .flex()
        .flex_col()
        .w(px(design::INSPECTOR_W))
        .h_full()
        .flex_shrink_0()
        .bg(rgb(design::PANEL))
        .border_l_1()
        .border_color(rgb(design::BORDER))
        .text_sm()
        .child(
            div()
                .id("vfx-inspector-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .p_3()
                .overflow_y_scroll()
                .child(panel),
        )
}
