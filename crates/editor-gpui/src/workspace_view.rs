//! Workspace rail: dense asset/layer/frame/file lists with clear selection
//! and an actionable empty state.
use editor_core::ShellState;
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;

pub(super) fn workspace_panel(
    shell: &ShellState,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let mut panel = div()
        .flex()
        .flex_col()
        .w(px(design::SIDEBAR_W))
        .h_full()
        .p_3()
        .gap_3()
        .bg(rgb(design::PANEL))
        .border_r_1()
        .border_color(rgb(design::BORDER))
        .text_sm();
    panel = panel.child(design::section_header(
        "Project",
        Some(format!(
            "{} assets · {} scenes",
            shell.workspace.sprites.len(),
            shell.workspace.scenes.len()
        )),
    ));
    if shell.workspace.sprites.is_empty() {
        panel = panel.child(design::empty_state(
            "No sprites in assets/",
            "Create assets/<name>.png or run engine art todo <name>",
        ));
    } else {
        for (index, name) in shell.workspace.sprites.iter().enumerate() {
            let name_for_click = name.clone();
            let selected = name == &shell.document.name;
            panel = panel.child(
                div()
                    .id(("sprite", index))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .w_full()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        design::ELEVATED
                    } else {
                        design::SURFACE
                    }))
                    .border_1()
                    .border_color(rgb(if selected {
                        design::ACCENT
                    } else {
                        design::BORDER
                    }))
                    .hover(|style| style.bg(rgb(design::HOVER)))
                    .text_color(rgb(if selected {
                        design::TEXT
                    } else {
                        design::TEXT_MUTED
                    }))
                    .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                        if let Err(err) = this.shell.open_asset(&name_for_click) {
                            this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                        }
                        cx.notify();
                    }))
                    .child(design::status_dot(if selected {
                        design::PINK
                    } else {
                        design::TEXT_FAINT
                    }))
                    .child(name.clone()),
            );
        }
    }
    panel = panel.child(design::divider());
    panel = panel.child(super::edit_view::layers_and_frames(shell, cx));
    panel = panel.child(design::divider());
    let files = shell.workspace.files.iter().take(12).map(|file| {
        div()
            .text_xs()
            .text_color(rgb(design::TEXT_FAINT))
            .child(file.clone())
    });
    panel = panel.child(
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(design::section_header(
                "Files",
                Some(format!("{} in project", shell.workspace.files.len())),
            ))
            .children(files),
    );
    panel
}
