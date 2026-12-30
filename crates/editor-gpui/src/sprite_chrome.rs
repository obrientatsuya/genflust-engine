//! Sprite editor chrome: black programme bar with ASCII cartouche, glyph
//! command ribbon and vellum footer.
use editor_core::{ConflictPolicy, ShellAction};
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;
use crate::design_copy as copy;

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
                    .child(design::icon_glyph(
                        design::Icon::QuillInk,
                        design::INK_MUTED,
                    ))
                    .child(
                        div()
                            .font_family(design::font_display())
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(design::INK_MUTED))
                            .flex_shrink_0()
                            .child(copy::SPRITES),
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
                            .font_weight(gpui::FontWeight::SEMIBOLD)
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
                            .child(format!(
                                "{}x{} | {} {revision}",
                                doc.width,
                                doc.height,
                                copy::REV
                            )),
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
                        design::icon_button(
                            "open-setup",
                            design::Icon::MetalGate,
                            copy::NEW_IMPORT,
                            design::ButtonKind::OnDark,
                        )
                        .on_click(cx.listener(
                            |this: &mut Self, _, _, cx| {
                                this.setup_open = !this.setup_open;
                                if this.setup_open {
                                    this.guide_open = false;
                                }
                                this.text_focus = None;
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        design::icon_button(
                            "open-guide",
                            design::Icon::Compass,
                            copy::GUIDE,
                            design::ButtonKind::OnDark,
                        )
                        .on_click(cx.listener(
                            |this: &mut Self, _, _, cx| {
                                this.guide_open = !this.guide_open;
                                if this.guide_open {
                                    this.setup_open = false;
                                }
                                this.text_focus = None;
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        design::icon_button(
                            "open-commands",
                            design::Icon::Cog,
                            copy::COMMANDS,
                            design::ButtonKind::OnDark,
                        )
                        .on_click(cx.listener(
                            |this: &mut Self, _, _, cx| {
                                this.command_open = !this.command_open;
                                cx.notify();
                            },
                        )),
                    )
                    .child(design::keycap_dark(copy::CTRL_K))
                    .child(
                        design::icon_button(
                            "validate",
                            design::Icon::Anvil,
                            copy::VALIDATE,
                            design::ButtonKind::OnDark,
                        )
                        .on_click(cx.listener(
                            |this: &mut Self, _, _, cx| {
                                this.run_action(ShellAction::Check);
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        design::icon_button(
                            "save",
                            design::Icon::Save,
                            copy::SAVE,
                            design::ButtonKind::OnDarkPrimary,
                        )
                        .on_click(cx.listener(
                            |this: &mut Self, _, _, cx| {
                                let _ = this.shell.save();
                                cx.notify();
                            },
                        )),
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
            .child(design::section_header(
                copy::COMMANDS,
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
                        design::button("cmd-save", copy::SAVE, design::ButtonKind::Primary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                let _ = this.shell.save();
                                this.command_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button(
                            "cmd-force",
                            copy::FORCE_SAVE,
                            design::ButtonKind::Secondary,
                        )
                        .on_click(cx.listener(
                            |this: &mut Self, _, _, cx| {
                                if let Err(err) =
                                    this.shell.session.save_with(ConflictPolicy::Overwrite)
                                {
                                    this.shell.last_error =
                                        Some(format!("{}: {}", err.code, err.msg));
                                }
                                this.shell.sync_from_session();
                                this.command_open = false;
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        design::button("cmd-undo", copy::UNDO, design::ButtonKind::Ghost).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                this.shell.undo();
                                this.command_open = false;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        design::button("cmd-redo", copy::REDO, design::ButtonKind::Ghost).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                this.shell.redo();
                                this.command_open = false;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        design::button("cmd-reload", copy::RELOAD_ASSET, design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.run_action(ShellAction::ReloadAsset);
                                this.command_open = false;
                                cx.notify();
                            })),
                    ),
            )
    }

    pub(super) fn footer(&self) -> impl IntoElement {
        let (tone, text) = if let Some(err) = &self.shell.last_error {
            (design::Tone::Err, err.clone())
        } else if !self.shell.diagnostics.is_empty() {
            (
                design::Tone::Warn,
                format!(
                    "{} {}: {}",
                    self.shell.diagnostics.len(),
                    copy::DIAGNOSTICS,
                    self.shell.diagnostics[0]
                ),
            )
        } else {
            (design::Tone::Ok, self.shell.status.clone())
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
                    .child(design::status_dot(tone))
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
                    .child(design::keycap("Ctrl+S"))
                    .child(copy::SAVE)
                    .child(design::keycap("Ctrl+Z"))
                    .child(copy::UNDO),
            )
    }
}
