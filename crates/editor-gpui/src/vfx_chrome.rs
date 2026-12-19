//! VFX editor chrome: ink-blue programme bar, command ribbon and footer.
use editor_core::ConflictPolicy;
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::vfx_view::VfxView;

impl VfxView {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let session = &self.session;
        let revision: String = session.revision.chars().take(8).collect();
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
                            .child("VFX"),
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
                            .child(session.name.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::INK_FAINT))
                            .flex_shrink_0()
                            .child(format!("schema {} | rev {revision}", session.doc.schema)),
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
                        design::button("vfx-commands", "Commands", design::ButtonKind::OnDark)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.command_open = !this.command_open;
                                cx.notify();
                            })),
                    )
                    .child(design::keycap_dark("Ctrl K"))
                    .child(
                        design::button("vfx-reload", "Reload", design::ButtonKind::OnDark)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                let result = this.session.reload_external();
                                this.attempt(result);
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("vfx-save", "Save", design::ButtonKind::OnDarkPrimary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                let result = this.session.save();
                                this.attempt(result);
                                cx.notify();
                            })),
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
                            .child("Space fire | . step | Ctrl+S save | Ctrl+Z/Y history"),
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
                        design::button("vfx-cmd-trigger", "Fire", design::ButtonKind::Primary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.trigger_preview();
                                this.command_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("vfx-cmd-step", "Step", design::ButtonKind::Secondary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.step_preview();
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("vfx-cmd-undo", "Undo", design::ButtonKind::Ghost).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                this.session.undo();
                                this.last_error = None;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        design::button("vfx-cmd-redo", "Redo", design::ButtonKind::Ghost).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                this.session.redo();
                                this.last_error = None;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        design::button("vfx-cmd-force", "Force save", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                let result = this.session.save_with(ConflictPolicy::Overwrite);
                                this.attempt(result);
                                this.command_open = false;
                                cx.notify();
                            })),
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
                            .child(msg),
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
                    .child(design::keycap("Space"))
                    .child("fire")
                    .child(design::keycap("."))
                    .child("step")
                    .child(design::keycap("Ctrl+S"))
                    .child("save"),
            )
    }
}
