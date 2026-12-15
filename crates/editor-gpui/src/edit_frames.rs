//! Layers panel for the sprite editor (flat monochrome rail).
use editor_core::ShellState;
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;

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
            .py_1()
            .cursor_pointer()
            .hover(|style| style.bg(rgb(design::HOVER)))
            .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                let _ = this.shell.session.set_active_layer(index);
                this.shell.sync_from_session();
                cx.notify();
            }))
            .child(div().w(px(2.)).h(px(14.)).bg(rgb(if selected {
                design::TEXT
            } else {
                design::PANEL
            })))
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .text_color(rgb(if selected {
                        design::TEXT
                    } else {
                        design::TEXT_MUTED
                    }))
                    .child(format!("{name}{}", if visible { "" } else { " (hidden)" })),
            )
            .child(
                design::button(
                    ("layer-vis", index),
                    if visible { "Hide" } else { "Show" },
                    design::ButtonKind::Ghost,
                )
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
                .child(design::section_header(
                    "Layers",
                    Some(format!("{}", shell.session.layer_count())),
                ))
                .child(
                    design::button("add-layer", "+ layer", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this: &mut EditorView, _, _, cx| {
                            let name = format!("layer_{}", this.shell.session.layer_count() + 1);
                            if let Err(err) = this.shell.session.add_layer(&name) {
                                this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                            }
                            this.shell.sync_from_session();
                            cx.notify();
                        }),
                    ),
                ),
        )
        .child(div().flex().flex_col().children(layers))
}
