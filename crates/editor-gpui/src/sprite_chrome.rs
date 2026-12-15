//! Sprite editor chrome: flat header, command menu and status footer.
use editor_core::{ConflictPolicy, ShellAction};
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, rgb};

use super::design;
use super::view::EditorView;

impl EditorView {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let doc = &self.shell.document;
        let revision: String = doc.revision.chars().take(8).collect();
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_4()
            .py_3()
            .bg(rgb(design::PANEL))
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
                            .font_family(design::font_serif())
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Genflust"),
                    )
                    .child(div().text_color(rgb(design::TEXT_FAINT)).child("/"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(design::TEXT_MUTED))
                            .child("Sprites"),
                    )
                    .child(div().text_color(rgb(design::TEXT_FAINT)).child("/"))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(design::TEXT))
                            .child(doc.name.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::TEXT_FAINT))
                            .child(format!("{}x{}  {revision}", doc.width, doc.height)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        design::button("open-setup", "New / Import", design::ButtonKind::Secondary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.setup_open = !this.setup_open;
                                if this.setup_open {
                                    this.guide_open = false;
                                }
                                this.text_focus = None;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("open-guide", "Guide", design::ButtonKind::Ghost).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                this.guide_open = !this.guide_open;
                                if this.guide_open {
                                    this.setup_open = false;
                                }
                                this.text_focus = None;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        design::button("open-commands", "Commands", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.command_open = !this.command_open;
                                cx.notify();
                            })),
                    )
                    .child(design::keycap("Ctrl K"))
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
        div()
            .flex()
            .flex_col()
            .gap_2()
            .px_4()
            .py_3()
            .bg(rgb(design::PANEL))
            .border_b_1()
            .border_color(rgb(design::BORDER))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(design::section_header("Commands", Some("Ctrl+K".into())))
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::TEXT_FAINT))
                            .child("B pencil  E eraser  I eyedropper  U bucket  C select  V move"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        design::button("cmd-save", "Save", design::ButtonKind::Primary).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                let _ = this.shell.save();
                                this.command_open = false;
                                cx.notify();
                            }),
                        ),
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
                        design::button("cmd-undo", "Undo", design::ButtonKind::Ghost).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                this.shell.undo();
                                this.command_open = false;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        design::button("cmd-redo", "Redo", design::ButtonKind::Ghost).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                this.shell.redo();
                                this.command_open = false;
                                cx.notify();
                            }),
                        ),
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
            .px_4()
            .py_2()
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
                    .child(div().text_color(rgb(design::TEXT_MUTED)).child(text)),
            )
            .child(
                div()
                    .font_family(design::font_mono())
                    .text_color(rgb(design::TEXT_FAINT))
                    .child("Drop PSD/PNG to import  ·  Ctrl+S save  Ctrl+Z undo  Ctrl+K commands"),
            )
    }
}
