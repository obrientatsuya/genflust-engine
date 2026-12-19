//! Scene editor chrome: ink-blue programme bar and light status footer.
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::scene_view::SceneView;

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
                            .child("SCENES"),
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
                            .child(self.doc.scene_name()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::INK_FAINT))
                            .flex_shrink_0()
                            .child(format!("{} | rev {revision}", self.doc.rel_path())),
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
                        design::button("scene-reload", "Reload", design::ButtonKind::OnDark)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.reload();
                                cx.notify();
                            })),
                    )
                    .child(
                        design::button("scene-undo", "Undo", design::ButtonKind::OnDark).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                this.doc.undo();
                                this.ensure_selection();
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        design::button("scene-redo", "Redo", design::ButtonKind::OnDark).on_click(
                            cx.listener(|this: &mut Self, _, _, cx| {
                                this.doc.redo();
                                this.ensure_selection();
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        design::button("scene-save", "Save", design::ButtonKind::OnDarkPrimary)
                            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                                this.save();
                                cx.notify();
                            })),
                    ),
            )
    }

    pub(super) fn footer(&self) -> impl IntoElement {
        let (is_err, msg) = &self.status;
        design::footer_bar()
            .font_family(design::font_mono())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .min_w(px(0.))
                    .child(design::status_dot(if *is_err {
                        design::ERR
                    } else {
                        design::OK
                    }))
                    .child(
                        div()
                            .text_color(rgb(if *is_err {
                                design::ERR
                            } else {
                                design::TEXT_MUTED
                            }))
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
                    .child("Click/drag stage to select and move")
                    .child(design::keycap("Ctrl+S"))
                    .child("save")
                    .child(design::keycap("Ctrl+Z"))
                    .child("undo"),
            )
    }
}
