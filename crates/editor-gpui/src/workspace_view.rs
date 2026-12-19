//! Sprite workspace rail: ink-blue index of assets, layers and project files
//! with gold selection cells and compact show/hide controls.
use editor_core::ShellState;
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;

pub(super) fn workspace_panel(
    shell: &ShellState,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let mut panel = design::rail_panel(design::SIDEBAR_W)
        .id("workspace-panel")
        .gap_3();
    panel = panel.child(design::rail_header(
        "Assets",
        Some(format!("{}", shell.workspace.sprites.len())),
    ));
    if shell.workspace.sprites.is_empty() {
        panel = panel.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .rounded(px(4.))
                .bg(rgb(design::INK_DEEP))
                .border_1()
                .border_color(rgb(design::INK_LINE))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(design::INK_TEXT))
                        .child("No sprites yet"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(design::INK_MUTED))
                        .child("Create assets/<name>.png or run engine art todo <name>."),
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
                let mut row = div()
                    .id(("sprite", index))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .w_full()
                    .px_1()
                    .py(px(4.))
                    .rounded(px(3.))
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        design::INK_HOVER
                    } else {
                        design::INK_RAIL
                    }))
                    .hover(|style| style.bg(rgb(design::INK_HOVER)))
                    .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                        if let Err(err) = this.shell.open_asset(&name_for_click) {
                            this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w(px(5.))
                            .h(px(5.))
                            .flex_shrink_0()
                            .bg(rgb(if selected {
                                design::GOLD
                            } else {
                                design::INK_LINE
                            })),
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
                                design::INK_TEXT
                            } else {
                                design::INK_MUTED
                            }))
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::INK_FAINT))
                            .child(format!("{:02}", index + 1)),
                    );
                if selected {
                    row = row.border_1().border_color(rgb(design::GOLD));
                }
                row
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
                "Files",
                Some(format!("{}", shell.workspace.files.len())),
            ))
            .children(files),
    )
}

fn rail_rule() -> gpui::Div {
    div().h(px(1.)).w_full().bg(rgb(design::INK_LINE))
}
