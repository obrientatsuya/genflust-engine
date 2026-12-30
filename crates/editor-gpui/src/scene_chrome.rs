//! Scene editor chrome: black programme bar with ASCII cartouche and vellum
//! status footer.
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::scene_view::SceneView;
use crate::design_copy as copy;

impl SceneView {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let revision: String = self.doc.revision().chars().take(8).collect();
        design::app_bar()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .min_w(px(0.))
                    .child(design::brand_mark(design::GOLD))
                    .child(design::icon_glyph(design::Icon::Tower, design::INK_MUTED))
                    .child(
                        div()
                            .font_family(design::font_display())
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(design::INK_MUTED))
                            .flex_shrink_0()
                            .child(copy::SCENES),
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
                            .child(self.doc.scene_name()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::INK_FAINT))
                            .flex_shrink_0()
                            .child(format!(
                                "{} | {} {revision}",
                                self.doc.rel_path(),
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
                            "scene-reload",
                            design::Icon::Clockwork,
                            copy::RELOAD,
                            design::ButtonKind::OnDark,
                        )
                        .on_click(cx.listener(
                            |this: &mut Self, _, _, cx| {
                                this.reload();
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        design::button("scene-undo", copy::UNDO, design::ButtonKind::OnDark)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.doc.undo();
                                this.ensure_selection();
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("scene-redo", copy::REDO, design::ButtonKind::OnDark)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.doc.redo();
                                this.ensure_selection();
                                cx.notify();
                            })),
                    )
                    .child(
                        design::icon_button(
                            "scene-save",
                            design::Icon::Save,
                            copy::SAVE,
                            design::ButtonKind::OnDarkPrimary,
                        )
                        .on_click(cx.listener(
                            |this: &mut Self, _, _, cx| {
                                this.save();
                                cx.notify();
                            },
                        )),
                    ),
            )
    }

    pub(super) fn footer(&self) -> impl IntoElement {
        let (is_err, msg) = &self.status;
        let tone = if *is_err {
            design::Tone::Err
        } else {
            design::Tone::Ok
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
                            .child(msg.clone()),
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
                    .child(design::keycap("Drag"))
                    .child("move")
                    .child(design::keycap("Ctrl+S"))
                    .child(copy::SAVE)
                    .child(design::keycap("Ctrl+Z"))
                    .child(copy::UNDO),
            )
    }
}
