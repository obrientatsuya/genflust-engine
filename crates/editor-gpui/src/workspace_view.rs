//! Sprite workspace rail: black index of assets, layers and project files
//! with inverted selection cells and compact show/hide controls.
use editor_core::ShellState;
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;
use crate::design_copy as copy;

pub(super) fn workspace_panel(
    shell: &ShellState,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let mut panel = design::rail_panel(design::SIDEBAR_W)
        .id("workspace-panel")
        .gap_3();
    panel = panel.child(design::rail_header(
        design::Icon::Gem,
        copy::ASSETS,
        Some(format!("{}", shell.workspace.sprites.len())),
    ));
    if shell.workspace.sprites.is_empty() {
        panel = panel.child(
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .p_2()
                .bg(rgb(design::INK_DEEP))
                .border_1()
                .border_color(rgb(design::INK_LINE))
                .child(design::ascii_art(
                    crate::design_ascii::EMPTY_SPRITE,
                    design::INK_MUTED,
                ))
                .child(
                    design::icon_button(
                        "assets-empty-new",
                        design::Icon::QuillInk,
                        copy::NEW_IMPORT,
                        design::ButtonKind::OnDarkPrimary,
                    )
                    .on_click(cx.listener(
                        |this: &mut EditorView, _, _, cx| {
                            this.setup_open = true;
                            this.guide_open = false;
                            this.text_focus = None;
                            cx.notify();
                        },
                    )),
                ),
        );
    } else {
        let list = shell
            .workspace
            .sprites
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let name_for_click = name.clone();
                let selected = name == &shell.document.name;
                div()
                    .id(("sprite", index))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .w_full()
                    .px_1()
                    .py(px(4.))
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
                        if let Err(err) = this.shell.open_asset(&name_for_click) {
                            this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                        }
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
                            .child(if selected { copy::SELECT_PREFIX } else { " " }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .text_sm()
                            .font_family(design::font_display())
                            .font_weight(if selected {
                                FontWeight::BOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(rgb(if selected {
                                design::GOLD_TEXT
                            } else {
                                design::INK_TEXT
                            }))
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(if selected {
                                design::GOLD_TEXT
                            } else {
                                design::INK_FAINT
                            }))
                            .child(format!("{:02}", index + 1)),
                    )
            });
        panel = panel.child(div().flex().flex_col().gap(px(2.)).children(list));
    }
    panel = panel.child(rail_rule());
    panel = panel.child(super::edit_view::layers_panel(shell, cx));
    panel = panel.child(rail_rule());
    let files = shell.workspace.files.iter().take(10).map(|file| {
        div()
            .text_xs()
            .font_family(design::font_mono())
            .text_color(rgb(design::INK_FAINT))
            .truncate()
            .child(file.clone())
    });
    panel.child(
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(design::rail_header(
                design::Icon::ScrollUnfurled,
                copy::FILES,
                Some(format!("{}", shell.workspace.files.len())),
            ))
            .children(files),
    )
}

fn rail_rule() -> gpui::Div {
    div().h(px(1.)).w_full().bg(rgb(design::INK_LINE))
}
