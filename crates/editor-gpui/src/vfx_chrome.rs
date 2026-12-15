//! VFX editor chrome: studio command bar, Ctrl+K palette and status footer.
use editor_core::ConflictPolicy;
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::vfx_view::VfxView;

impl VfxView {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let session = &self.session;
        let revision = session.revision.chars().take(8).collect::<String>();
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_3()
            .py_2()
            .bg(design::gradient(115.0, 0x17122F, design::PANEL))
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
                                    .child("VFX STUDIO"),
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
                            .child(session.name.clone()),
                    )
                    .child(design::badge(
                        format!("VFX schema {}", session.doc.schema),
                        design::PURPLE,
                    ))
                    .child(design::badge(format!("rev {revision}"), design::TEXT_MUTED)),
            )
            .child(
                design::button(
                    "vfx-commands",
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
                        design::button("vfx-reload", "Reload", design::ButtonKind::Secondary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                let result = this.session.reload_external();
                                this.attempt(result);
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("vfx-save", "Save", design::ButtonKind::Primary).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                let result = this.session.save();
                                this.attempt(result);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        design::button("vfx-save-force", "Force", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                let result = this.session.save_with(ConflictPolicy::Overwrite);
                                this.attempt(result);
                                cx.notify();
                            })),
                    ),
            )
    }

    pub(super) fn command_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .flex_wrap()
            .gap_2()
            .px_3()
            .py_2()
            .bg(rgb(design::ELEVATED))
            .border_b_1()
            .border_color(rgb(design::ACCENT))
            .child(design::badge("COMMAND PALETTE", design::ACCENT))
            .child(
                design::button(
                    "vfx-cmd-trigger",
                    "Fire  Space",
                    design::ButtonKind::Primary,
                )
                .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                    this.trigger_preview();
                    this.command_open = false;
                    cx.notify();
                })),
            )
            .child(
                design::button("vfx-cmd-step", "Step  .", design::ButtonKind::Secondary).on_click(
                    cx.listener(|this: &mut Self, _, _, cx| {
                        this.step_preview();
                        cx.notify();
                    }),
                ),
            )
            .child(
                design::button("vfx-cmd-undo", "Undo  Ctrl+Z", design::ButtonKind::Ghost).on_click(
                    cx.listener(|this: &mut Self, _, _, cx| {
                        this.session.undo();
                        this.last_error = None;
                        cx.notify();
                    }),
                ),
            )
            .child(
                design::button("vfx-cmd-redo", "Redo  Ctrl+Y", design::ButtonKind::Ghost).on_click(
                    cx.listener(|this: &mut Self, _, _, cx| {
                        this.session.redo();
                        this.last_error = None;
                        cx.notify();
                    }),
                ),
            )
    }

    pub(super) fn footer(&self) -> impl IntoElement {
        let (color, msg) = if let Some(err) = &self.last_error {
            (design::ERR, err.clone())
        } else if !self.session.issues.is_empty() {
            let first = &self.session.issues[0];
            (design::WARN, format!("{}: {}", first.code, first.msg))
        } else {
            (design::OK, self.session.status.clone())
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
                    .child(div().text_color(rgb(color)).child(msg)),
            )
            .child(
                div().text_color(rgb(design::TEXT_FAINT)).child(
                    "Space fire · . step · Ctrl+S save · Ctrl+Z/Y history · Ctrl+K commands",
                ),
            )
    }
}
