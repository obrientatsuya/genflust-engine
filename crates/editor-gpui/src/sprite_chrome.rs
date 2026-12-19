//! Sprite editor chrome: ink-blue programme bar, command ribbon and footer.
use editor_core::{ConflictPolicy, ShellAction};
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;

impl EditorView {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let doc = &self.shell.document;
        let revision: String = doc.revision.chars().take(8).collect();
        design::app_bar()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .min_w(px(0.))
                    .child(design::brand_mark(design::GOLD))
                    .child(
                        div()
                            .font_family(design::font_display())
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(design::INK_TEXT))
                            .flex_shrink_0()
                            .child("GENFLUST"),
                    )
                    .child(
                        div()
                            .font_family(design::font_mono())
                            .text_xs()
                            .text_color(rgb(design::INK_FAINT))
                            .child("/"),
                    )
                    .child(
                        div()
                            .font_family(design::font_display())
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(design::INK_MUTED))
                            .flex_shrink_0()
                            .child("SPRITES"),
                    )
                    .child(
                        div()
                            .font_family(design::font_mono())
                            .text_xs()
                            .text_color(rgb(design::INK_FAINT))
                            .child("/"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(design::INK_TEXT))
                            .truncate()
                            .child(doc.name.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::INK_FAINT))
                            .flex_shrink_0()
                            .child(format!("{}x{} | rev {revision}", doc.width, doc.height)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .flex_shrink_0()
                    .child(
                        design::button("open-setup", "New / Import", design::ButtonKind::OnDark)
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
                        design::button("open-guide", "Guide", design::ButtonKind::OnDark).on_click(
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
                        design::button("open-commands", "Commands", design::ButtonKind::OnDark)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.command_open = !this.command_open;
                                cx.notify();
                            })),
                    )
                    .child(design::keycap_dark("Ctrl K"))
                    .child(
                        design::button("validate", "Validate", design::ButtonKind::OnDark)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.run_action(ShellAction::Check);
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("save", "Save", design::ButtonKind::OnDarkPrimary).on_click(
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
            .flex_shrink_0()
            .bg(rgb(design::SURFACE))
            .border_b_1()
            .border_color(rgb(design::BORDER))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(design::section_header("Commands", Some("Ctrl+K".into())))
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::TEXT_FAINT))
                            .truncate()
                            .child(
                                "B pencil | E eraser | I eyedropper | U bucket | C select | V move",
                            ),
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
        design::footer_bar()
            .font_family(design::font_mono())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .min_w(px(0.))
                    .child(design::status_dot(color))
                    .child(
                        div()
                            .text_color(rgb(design::TEXT_MUTED))
                            .truncate()
                            .child(text),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .flex_shrink_0()
                    .text_color(rgb(design::TEXT_FAINT))
                    .child("Drop PSD/PNG to import")
                    .child(design::keycap("Ctrl+S"))
                    .child("save")
                    .child(design::keycap("Ctrl+Z"))
                    .child("undo"),
            )
    }
}
