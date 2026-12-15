//! Painel Workspace (Linear-like): lista densa de assets/layers/frames com
//! contagem precisa, seleção clara e estado vazio com próxima ação (RCD).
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
        .border_1()
        .border_color(rgb(design::BORDER))
        .text_sm();
    panel = panel.child(design::section_header(
        "Projeto",
        Some(format!(
            "{} assets · {} cenas",
            shell.workspace.sprites.len(),
            shell.workspace.scenes.len()
        )),
    ));
    if shell.workspace.sprites.is_empty() {
        panel = panel.child(design::empty_state(
            "Nenhum sprite em assets/",
            "Crie assets/<nome>.png ou rode engine art todo <nome>",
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
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        design::ELEVATED
                    } else {
                        design::PANEL
                    }))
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
                    .child(div().w(px(6.)).h(px(6.)).rounded_sm().bg(rgb(if selected {
                        design::ACCENT
                    } else {
                        design::TEXT_FAINT
                    })))
                    .child(name.clone()),
            );
        }
    }
    panel = panel.child(div().h(px(1.)).w_full().bg(rgb(design::BORDER)));
    panel = panel.child(super::edit_view::layers_and_frames(shell, cx));
    panel = panel.child(div().h(px(1.)).w_full().bg(rgb(design::BORDER)));
    let files = shell.workspace.files.iter().take(12).map(|file| {
        div()
            .text_xs()
            .text_color(rgb(design::TEXT_FAINT))
            .child(file.clone())
    });
    panel.child(
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(design::section_header(
                "Arquivos",
                Some(format!("{} no projeto", shell.workspace.files.len())),
            ))
            .children(files),
    )
}
