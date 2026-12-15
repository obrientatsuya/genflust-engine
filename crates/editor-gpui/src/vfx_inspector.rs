//! Inspetor de VFX (Zed-like property rail): formulários compactos para
//! emissor, curvas/keyframes, gradiente, tela, tween/easing e som. Toda edição
//! passa pela validação única do `VfxSession` (E160) e entra no histórico.
use editor_core::CurveProperty;
use gpui::{
    Context, Div, ElementId, IntoElement, ParentElement, Stateful, Styled, div, prelude::*, px, rgb,
};

use super::design;
use super::vfx_view::VfxView;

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

pub(super) fn row(label: &str, value: String, accent: u32) -> Div {
    design::field_row(label, value, accent)
}

pub(super) fn inspector(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let session = &view.session;
    let mut panel = div()
        .id("vfx-inspector")
        .flex()
        .flex_col()
        .w(px(design::INSPECTOR_W))
        .h_full()
        .p_3()
        .gap_3()
        .overflow_y_scroll()
        .bg(rgb(design::PANEL))
        .border_1()
        .border_color(rgb(design::BORDER))
        .text_sm();

    // Emissores
    panel = panel.child(design::section_header(
        "Emissor",
        Some(format!("{} de 4", session.doc.emitters.len())),
    ));
    panel = panel.child(action_btn(
        "emitter-add",
        "+ emissor",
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

    // Curvas
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        "Curvas de vida",
        Some("0..1 normalizado".into()),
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
                        "amostra min {min:.2} max {max:.2} · faixa {lo}..{hi} (clip no extremo)"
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
                .flex_row()
                .items_center()
                .gap_1()
                .px_1()
                .rounded_md()
                .bg(rgb(if selected {
                    design::ELEVATED
                } else {
                    design::SURFACE
                }))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(design::TEXT))
                        .child(format!("#{kindex} t={t:.2} v={v:.2}")),
                )
                .child(action_btn(
                    ("k-pick", kindex),
                    "•",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| this.selected_key = kindex,
                ))
                .child(action_btn(
                    ("k-tm", kindex),
                    "t-",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this
                            .session
                            .move_curve_key(prop, kindex, (t - 0.05).max(0.0), v);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    ("k-tp", kindex),
                    "t+",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this
                            .session
                            .move_curve_key(prop, kindex, (t + 0.05).min(1.0), v);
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
                    "rem",
                    design::ButtonKind::Ghost,
                    cx,
                    move |this| {
                        let r = this.session.remove_curve_key(prop, kindex);
                        this.attempt(r);
                    },
                )),
        );
    }
    let prop = view.selected_curve;
    let mid_value = session.curve(prop).sample(0.5);
    panel = panel.child(action_btn(
        "curve-add",
        "+ chave em t=0.5",
        design::ButtonKind::Ghost,
        cx,
        move |this| {
            let r = this.session.set_curve_key(prop, 0.5, mid_value, None, None);
            this.attempt(r.map(|_| ()));
        },
    ));

    // Gradiente
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        "Gradiente (só paleta)",
        Some("política step".into()),
    ));
    let swatches = session
        .doc
        .gradient
        .colors
        .iter()
        .enumerate()
        .map(|(i, color)| {
            let c = *color;
            let rgba = session.palette.rgba(c);
            let rgbv = (u32::from(rgba.r) << 16) | (u32::from(rgba.g) << 8) | u32::from(rgba.b);
            action_btn(
                ("grad", i),
                &format!("{i}:{c}"),
                design::ButtonKind::Ghost,
                cx,
                move |this| {
                    let next = (c + 1) % 32;
                    let r = this.session.set_gradient_color(i, next);
                    this.attempt(r);
                },
            )
            .bg(rgb(rgbv))
            .text_color(rgb(if c > 7 { design::BG } else { design::TEXT }))
        });
    panel = panel.child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap_1()
            .children(swatches),
    );
    panel = panel.child(
        div()
            .flex()
            .flex_row()
            .gap_1()
            .child(action_btn(
                "grad-add",
                "+ cor",
                design::ButtonKind::Ghost,
                cx,
                |this| {
                    let r = this.session.add_gradient_color(1);
                    this.attempt(r);
                },
            ))
            .child(action_btn(
                "grad-rm",
                "- cor",
                design::ButtonKind::Ghost,
                cx,
                |this| {
                    let len = this.session.doc.gradient.colors.len();
                    let r = this.session.remove_gradient_color(len.saturating_sub(1));
                    this.attempt(r);
                },
            )),
    );
    panel = panel.child(super::vfx_inspector_extra::extra_sections(view, cx));
    panel
}
