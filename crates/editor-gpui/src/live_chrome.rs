//! Live View chrome: flat header controls and status footer.
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, rgb};

use super::design;
use super::live_view::LiveView;

impl LiveView {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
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
                            .child("Live"),
                    )
                    .child(div().text_color(rgb(design::TEXT_FAINT)).child("/"))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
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
                    .child(
                        div()
                            .mr_2()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::TEXT_FAINT))
                            .child(format!("tick {} | 60 Hz", self.frame.tick)),
                    )
                    .child(
                        design::button(
                            "live-pause",
                            if self.paused { "Resume" } else { "Pause" },
                            design::ButtonKind::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx))),
                    )
                    .child(
                        design::button("live-step", "Step", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this, _, _, cx| this.step(cx))),
                    )
                    .child(
                        design::button("live-restart", "Restart", design::ButtonKind::Ghost)
                            .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
                    ),
            )
    }

    pub(super) fn footer(&self) -> impl IntoElement {
        let (is_err, msg) = match &self.status {
            Some((err, msg)) => (*err, msg.clone()),
            None => (
                false,
                "Drag a component onto an entity. Drag numeric values to change them. Click the game to play.".into(),
            ),
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_4()
            .py_1()
            .bg(rgb(design::PANEL))
            .border_t_1()
            .border_color(rgb(design::BORDER))
            .text_xs()
            .font_family(design::font_mono())
            .child(
                div()
                    .text_color(rgb(if is_err {
                        design::ERR
                    } else {
                        design::TEXT_MUTED
                    }))
                    .child(msg),
            )
            .child(
                div()
                    .text_color(rgb(design::TEXT_FAINT))
                    .child("Arrows/WASD move  Space bomb  P pause  . step"),
            )
    }
}
