//! Live View chrome: ink-blue programme bar and quiet light footer.
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::live_view::LiveView;

impl LiveView {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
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
                            .child("LIVE"),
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
                            .child(self.project_name.clone()),
                    )
                    .child(design::tag(
                        if self.paused { "PAUSED" } else { "LIVE" },
                        if self.paused {
                            design::Tone::Warn
                        } else {
                            design::Tone::Ok
                        },
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .flex_shrink_0()
                    .child(
                        div()
                            .px_2()
                            .py(px(3.))
                            .rounded(px(3.))
                            .bg(rgb(design::INK_DEEP))
                            .border_1()
                            .border_color(rgb(design::INK_LINE))
                            .font_family(design::font_mono())
                            .text_xs()
                            .text_color(rgb(design::INK_MUTED))
                            .child(format!("tick {} | 60 Hz", self.frame.tick)),
                    )
                    .child(
                        design::button(
                            "live-pause",
                            if self.paused { "Resume" } else { "Pause" },
                            if self.paused {
                                design::ButtonKind::OnDarkPrimary
                            } else {
                                design::ButtonKind::OnDark
                            },
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx))),
                    )
                    .child(
                        design::button("live-step", "Step", design::ButtonKind::OnDark)
                            .on_click(cx.listener(|this, _, _, cx| this.step(cx))),
                    )
                    .child(
                        design::button("live-restart", "Restart", design::ButtonKind::OnDark)
                            .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
                    ),
            )
    }

    pub(super) fn footer(&self) -> impl IntoElement {
        let (is_err, msg) = match &self.status {
            Some((err, msg)) => (*err, msg.clone()),
            None => (
                false,
                "Click the game to play. Drag a component chip onto an entity; drag a numeric value to scrub it."
                    .to_string(),
            ),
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
                    .child(design::status_dot(if is_err {
                        design::ERR
                    } else {
                        design::OK
                    }))
                    .child(
                        div()
                            .text_color(rgb(if is_err {
                                design::ERR
                            } else {
                                design::TEXT_MUTED
                            }))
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
                    .child("WASD/Arrows move")
                    .child(design::keycap("Space"))
                    .child("bomb")
                    .child(design::keycap("P"))
                    .child("pause")
                    .child(design::keycap("."))
                    .child("step"),
            )
    }
}
