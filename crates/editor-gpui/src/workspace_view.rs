//! Workspace rail: plain asset/layer/frame/file lists with a 2px ink
//! selection bar and actionable empty states.
use editor_core::ShellState;
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;

pub(super) fn workspace_panel(
    shell: &ShellState,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let mut panel = div()
        .id("workspace-panel")
        .flex()
        .flex_col()
        .w(px(design::SIDEBAR_W))
        .h_full()
        .p_4()
        .gap_4()
        .overflow_y_scroll()
        .bg(rgb(design::PANEL))
        .border_r_1()
        .border_color(rgb(design::BORDER))
        .text_sm();
    panel = panel.child(design::section_header(
        "Assets",
        Some(format!("{}", shell.workspace.sprites.len())),
    ));
    if shell.workspace.sprites.is_empty() {
        panel = panel.child(design::empty_state(
            "No sprites yet",
            "Create assets/<name>.png or run engine art todo <name>",
        ));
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
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(design::HOVER)))
                    .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                        if let Err(err) = this.shell.open_asset(&name_for_click) {
                            this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                        }
                        cx.notify();
                    }))
                    .child(div().w(px(2.)).h(px(16.)).bg(rgb(if selected {
                        design::TEXT
                    } else {
                        design::PANEL
                    })))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(if selected {
                                design::TEXT
                            } else {
                                design::TEXT_MUTED
                            }))
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .ml_auto()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::TEXT_FAINT))
                            .child(format!("{:02}", index + 1)),
                    )
            });
        panel = panel.child(div().flex().flex_col().gap_1().children(list));
    }
    panel = panel.child(design::divider());
    panel = panel.child(super::edit_view::layers_and_frames(shell, cx));
    panel = panel.child(design::divider());
    let files = shell.workspace.files.iter().take(10).map(|file| {
        div()
            .text_xs()
            .font_family(design::font_mono())
            .text_color(rgb(design::TEXT_FAINT))
            .child(file.clone())
    });
    panel.child(
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(design::section_header(
                "Files",
                Some(format!("{}", shell.workspace.files.len())),
            ))
            .children(files),
    )
}
