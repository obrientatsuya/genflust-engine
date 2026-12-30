//! Palette-only gradient editor section.
use gpui::{Context, IntoElement, ParentElement, Styled, div, rgb};

use super::{design, vfx_inspector::action_btn, vfx_view::VfxView};
use crate::design_copy as copy;

pub(super) fn gradient_section(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let session = &view.session;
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
            let lum =
                0.299 * f32::from(rgba.r) + 0.587 * f32::from(rgba.g) + 0.114 * f32::from(rgba.b);
            action_btn(
                ("grad", i),
                format!("{i}:{c}"),
                design::ButtonKind::Ghost,
                cx,
                move |this| {
                    let next = (c + 1) % 32;
                    let r = this.session.set_gradient_color(i, next);
                    this.attempt(r);
                },
            )
            .bg(rgb(rgbv))
            .text_color(rgb(if lum > 150.0 {
                design::TEXT
            } else {
                design::ACCENT_TEXT
            }))
        });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(design::divider())
        .child(design::section_header(
            copy::GRADIENT,
            Some(copy::STEP_POLICY.into()),
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .children(swatches),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap_1()
                .child(action_btn(
                    "grad-add",
                    format!("+ {}", crate::design_copy::COLOR),
                    design::ButtonKind::Ghost,
                    cx,
                    |this| {
                        let r = this.session.add_gradient_color(1);
                        this.attempt(r);
                    },
                ))
                .child(action_btn(
                    "grad-rm",
                    format!("- {}", crate::design_copy::COLOR),
                    design::ButtonKind::Ghost,
                    cx,
                    |this| {
                        let len = this.session.doc.gradient.colors.len();
                        let r = this.session.remove_gradient_color(len.saturating_sub(1));
                        this.attempt(r);
                    },
                )),
        )
}
