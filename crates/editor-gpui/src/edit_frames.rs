//! Layers panel for the sprite editor (black rail, inverted selected cell).
use editor_core::ShellState;
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;
use crate::design_copy as copy;

pub(super) fn layers_panel(shell: &ShellState, cx: &mut Context<EditorView>) -> impl IntoElement {
    let layers = (0..shell.session.layer_count()).map(|index| {
        let layer = &shell.session.layers[index];
        let selected = shell.session.active_layer == index;
        let name = layer.name.clone();
        let visible = layer.visible;
        div()
            .id(("layer-row", index))
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .w_full()
            .px_1()
            .py(px(3.))
            .cursor_pointer()
            .bg(rgb(if selected {
                design::GOLD
            } else {
                design::INK_RAIL
            }))
            .hover(|style| {
                style.bg(rgb(if selected {
                    design::GOLD_HOVER
                } else {
                    design::INK_HOVER
                }))
            })
            .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                let _ = this.shell.session.set_active_layer(index);
                this.shell.sync_from_session();
                cx.notify();
            }))
            .child(
                div()
                    .flex_shrink_0()
                    .font_family(design::font_mono())
                    .text_xs()
                    .text_color(rgb(if selected {
                        design::GOLD_TEXT
                    } else {
                        design::INK_FAINT
                    }))
                    .child(if selected {
                        crate::design_copy::SELECT_PREFIX
                    } else {
                        " "
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .text_xs()
                    .font_family(design::font_mono())
                    .font_weight(if selected {
                        FontWeight::BOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(if selected {
                        design::GOLD_TEXT
                    } else {
                        design::INK_MUTED
                    }))
                    .child(format!("{name}{}", if visible { "" } else { copy::HIDDEN })),
            )
            .child(
                design::button(
                    ("layer-vis", index),
                    if visible { "Hide" } else { "Show" },
                    design::ButtonKind::OnDark,
                )
                .h(px(22.))
                .px_1()
                .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                    let _ = this.shell.session.set_layer_visible(index, !visible);
                    this.shell.sync_from_session();
                    cx.notify();
                })),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(px(0.))
                        .child(design::rail_header(
                            design::Icon::ScrollUnfurled,
                            crate::design_copy::LAYERS,
                            Some(format!("{}", shell.session.layer_count())),
                        )),
                )
                .child(
                    design::button("add-layer", copy::ADD_LAYER, design::ButtonKind::OnDark)
                        .h(px(22.))
                        .px_1()
                        .on_click(cx.listener(|this: &mut EditorView, _, _, cx| {
                            let name = format!("layer_{}", this.shell.session.layer_count() + 1);
                            if let Err(err) = this.shell.session.add_layer(&name) {
                                this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                            }
                            this.shell.sync_from_session();
                            cx.notify();
                        })),
                ),
        )
        .child(div().flex().flex_col().gap(px(2.)).children(layers))
}
