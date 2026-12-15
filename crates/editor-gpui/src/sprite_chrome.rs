//! Chrome do editor de sprites (Linear-like): header com breadcrumb/ação
//! primária, menu de comandos (Ctrl+K) e footer de status com próxima ação.
use editor_core::{ConflictPolicy, ShellAction};
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;

impl EditorView {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let doc = &self.shell.document;
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_3()
            .py_2()
            .bg(rgb(design::PANEL))
            .border_1()
            .border_color(rgb(design::BORDER))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .w(px(10.))
                            .h(px(10.))
                            .rounded_sm()
                            .bg(rgb(design::ACCENT)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(design::TEXT))
                            .child("GENFLUST"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(design::TEXT_FAINT))
                            .child("/"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(design::TEXT_MUTED))
                            .child("EDITOR DE SPRITE"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(design::TEXT_FAINT))
                            .child("/"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(design::TEXT))
                            .child(doc.name.clone()),
                    )
                    .child(design::badge(
                        format!("{}×{}", doc.width, doc.height),
                        design::INFO,
                    ))
                    .child(design::badge(
                        format!("rev {}", &doc.revision[..doc.revision.len().min(8)]),
                        design::TEXT_FAINT,
                    )),
            )
            .child(
                design::button(
                    "open-commands",
                    "Comandos  Ctrl+K",
                    design::ButtonKind::Ghost,
                )
                .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                    this.command_open = !this.command_open;
                    cx.notify();
                })),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        design::button("validate", "Validar", design::ButtonKind::Secondary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.run_action(ShellAction::Check);
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("save", "Salvar", design::ButtonKind::Primary).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                let _ = this.shell.save();
                                cx.notify();
                            }),
                        ),
                    ),
            )
    }

    pub(super) fn command_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let item = |label: &'static str, hint: &'static str, color: u32| {
            div()
                .text_xs()
                .text_color(rgb(color))
                .child(format!("{label}  ·  {hint}"))
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .px_3()
            .py_2()
            .bg(rgb(design::SURFACE))
            .border_1()
            .border_color(rgb(design::ACCENT))
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(design::ACCENT))
                    .child("MENU DE COMANDOS"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        design::button("cmd-save", "Salvar Ctrl+S", design::ButtonKind::Primary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                let _ = this.shell.save();
                                this.command_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("cmd-force", "Forçar save", design::ButtonKind::Secondary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                if let Err(err) =
                                    this.shell.session.save_with(ConflictPolicy::Overwrite)
                                {
                                    this.shell.last_error =
                                        Some(format!("{}: {}", err.code, err.msg));
                                }
                                this.shell.sync_from_session();
                                this.command_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("cmd-undo", "Desfazer Ctrl+Z", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.shell.undo();
                                this.command_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("cmd-redo", "Refazer Ctrl+Y", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.shell.redo();
                                this.command_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("cmd-reload", "Recarregar", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.run_action(ShellAction::ReloadAsset);
                                this.command_open = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(item(
                "Ferramentas",
                "B lápis · E borracha · I conta-gotas · U balde · C seleção · V mover",
                design::TEXT_MUTED,
            ))
    }

    pub(super) fn footer(&self) -> impl IntoElement {
        let (color, text) = if let Some(err) = &self.shell.last_error {
            (design::ERR, err.clone())
        } else if !self.shell.diagnostics.is_empty() {
            (
                design::WARN,
                format!(
                    "{} diagnóstico(s): {}",
                    self.shell.diagnostics.len(),
                    self.shell.diagnostics[0]
                ),
            )
        } else {
            (design::OK, self.shell.status.clone())
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_3()
            .py_1()
            .bg(rgb(design::PANEL))
            .border_1()
            .border_color(rgb(design::BORDER))
            .text_xs()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(div().w(px(6.)).h(px(6.)).rounded_sm().bg(rgb(color)))
                    .child(div().text_color(rgb(color)).child(text)),
            )
            .child(
                div()
                    .text_color(rgb(design::TEXT_FAINT))
                    .child("Ctrl+S salvar · Ctrl+Z desfazer · Ctrl+K comandos · Esc cancelar"),
            )
    }
}
