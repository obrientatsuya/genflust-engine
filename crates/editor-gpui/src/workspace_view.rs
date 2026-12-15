//! Painel Workspace do shell: sprites/cenas/controllers/systems e arquivos.

use editor_core::ShellState;
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::view::EditorView;

pub(super) fn workspace_panel(
    shell: &ShellState,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let mut panel = div()
        .flex()
        .flex_col()
        .w(px(260.))
        .h_full()
        .p_3()
        .gap_2()
        .bg(rgb(0x181825))
        .border_1()
        .border_color(rgb(0x313244))
        .text_sm()
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0x89b4fa))
                .child("Workspace"),
        );
    for (index, name) in shell.workspace.sprites.iter().enumerate() {
        let name_for_click = name.clone();
        let selected = name == &shell.document.name;
        panel = panel.child(
            div()
                .id(("sprite", index))
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .bg(if selected {
                    rgb(0x313244)
                } else {
                    rgb(0x181825)
                })
                .text_color(if selected {
                    rgb(0xf9e2af)
                } else {
                    rgb(0xcdd6f4)
                })
                .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                    if let Err(err) = this.shell.open_asset(&name_for_click) {
                        this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                    }
                    cx.notify();
                }))
                .child(format!("spr  {name}")),
        );
    }
    if shell.workspace.sprites.is_empty() {
        panel = panel.child(
            div()
                .text_color(rgb(0x6c7086))
                .child("(sem sprites em assets/)"),
        );
    }
    let files = shell.workspace.files.iter().take(24).map(|file| {
        div()
            .text_xs()
            .text_color(rgb(0x9399b2))
            .child(file.clone())
    });
    panel.child(
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .pt_2()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0x89b4fa))
                    .child("Projeto"),
            )
            .children(files),
    )
}
