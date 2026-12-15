//! Sprite editor chrome: command bar, Ctrl+K palette and status footer.
use editor_core::{ConflictPolicy, ShellAction};
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;

impl EditorView {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let doc = &self.shell.document;
        let revision = doc.revision.chars().take(8).collect::<String>();
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_3()
            .py_2()
            .bg(design::gradient(115.0, 0x15132B, design::PANEL))
            .border_b_1()
            .border_color(rgb(design::BORDER))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(24.))
                            .h(px(24.))
                            .rounded_md()
                            .bg(design::gradient(135.0, design::PINK, design::ACCENT))
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(design::TEXT))
                            .child("G"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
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
                                    .child("SPRITE STUDIO"),
                            ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(design::TEXT_FAINT))
                            .child("/"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(design::TEXT))
                            .child(doc.name.clone()),
                    )
                    .child(design::badge(
                        format!("{}×{}", doc.width, doc.height),
                        design::CYAN,
                    ))
                    .child(design::badge(format!("rev {revision}"), design::TEXT_MUTED)),
            )
            .child(
                design::button(
                    "open-commands",
                    "Commands  Ctrl+K",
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
                        design::button("validate", "Validate", design::ButtonKind::Secondary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.run_action(ShellAction::Check);
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("save", "Save", design::ButtonKind::Primary).on_click(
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
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .w_full()
                .px_2()
                .py_1()
                .rounded_md()
                .bg(rgb(design::SURFACE))
                .border_1()
                .border_color(rgb(design::BORDER))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(color))
                        .child(label),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(design::TEXT_FAINT))
                        .child(hint),
                )
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .px_3()
            .py_2()
            .bg(rgb(design::ELEVATED))
            .border_b_1()
            .border_color(rgb(design::ACCENT))
            .child(design::section_header(
                "Command palette",
                Some("Ctrl+K".into()),
            ))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        design::button("cmd-save", "Save  Ctrl+S", design::ButtonKind::Primary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                let _ = this.shell.save();
                                this.command_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("cmd-force", "Force save", design::ButtonKind::Secondary)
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
                        design::button("cmd-undo", "Undo  Ctrl+Z", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.shell.undo();
                                this.command_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("cmd-redo", "Redo  Ctrl+Y", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.shell.redo();
                                this.command_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("cmd-reload", "Reload asset", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.run_action(ShellAction::ReloadAsset);
                                this.command_open = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(item(
                "TOOLS",
                "B pencil · E eraser · I eyedropper · U bucket · C select · V move",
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
                    "{} diagnostic(s): {}",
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
            .border_t_1()
            .border_color(rgb(design::BORDER))
            .text_xs()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(design::status_dot(color))
                    .child(div().text_color(rgb(color)).child(text)),
            )
            .child(
                div()
                    .text_color(rgb(design::TEXT_FAINT))
                    .child("Ctrl+S save · Ctrl+Z undo · Ctrl+K commands · Esc cancel"),
            )
    }
}
