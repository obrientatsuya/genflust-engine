//! Live View chrome: black programme bar with ASCII cartouche, glyph
//! transport and LIVE `[>]` / PAUSED `[||]` stamp over a vellum footer.
use gpui::{
    Context, Div, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb,
};

use super::design;
use super::live_view::LiveView;
use crate::design_copy as copy;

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
                    .child(design::icon_glyph(design::Icon::Torch, design::INK_MUTED))
                    .child(
                        div()
                            .font_family(design::font_display())
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(design::INK_MUTED))
                            .flex_shrink_0()
                            .child(copy::LIVE),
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
                    .child(live_stamp(
                        if self.paused {
                            copy::PAUSED
                        } else {
                            copy::LIVE
                        },
                        self.paused,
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
                            .bg(rgb(design::INK_DEEP))
                            .border_1()
                            .border_color(rgb(design::INK_LINE))
                            .font_family(design::font_mono())
                            .text_xs()
                            .text_color(rgb(design::INK_MUTED))
                            .child(format!(
                                "{} {} | {}",
                                copy::TICK,
                                self.frame.tick,
                                copy::HZ60
                            )),
                    )
                    .child(
                        design::icon_button(
                            "live-pause",
                            if self.paused {
                                design::Icon::Torch
                            } else {
                                design::Icon::LockedFortress
                            },
                            if self.paused {
                                copy::RESUME
                            } else {
                                copy::PAUSE
                            },
                            if self.paused {
                                design::ButtonKind::OnDarkPrimary
                            } else {
                                design::ButtonKind::OnDark
                            },
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx))),
                    )
                    .child(
                        design::icon_button(
                            "live-step",
                            design::Icon::Hourglass,
                            copy::STEP,
                            design::ButtonKind::OnDark,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.step(cx))),
                    )
                    .child(
                        design::icon_button(
                            "live-restart",
                            design::Icon::Clockwork,
                            copy::RESTART,
                            design::ButtonKind::OnDark,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
                    ),
            )
    }

    pub(super) fn footer(&self) -> impl IntoElement {
        let (tone, msg) = match &self.status {
            Some((true, msg)) => (design::Tone::Err, msg.clone()),
            Some((false, msg)) => (design::Tone::Ok, msg.clone()),
            None => (design::Tone::Neutral, copy::READY.to_string()),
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
                            .text_color(rgb(if tone == design::Tone::Err {
                                design::TEXT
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
                    .child(design::keycap("WASD"))
                    .child("move")
                    .child(design::keycap("Space"))
                    .child("bomb")
                    .child(design::keycap("P"))
                    .child("pause")
                    .child(design::keycap("."))
                    .child("step"),
            )
    }
}

/// State stamp: LIVE is an inverted black block `[>] LIVE`, PAUSED is the
/// vellum chip `[||] PAUSED` with a strong outline (contract section 6).
fn live_stamp(label: &str, paused: bool) -> Div {
    let (bg, fg, border, glyph) = if paused {
        (
            design::SURFACE,
            design::TEXT,
            design::BORDER_STRONG,
            copy::STAMP_PAUSED,
        )
    } else {
        (
            design::ACCENT,
            design::ACCENT_TEXT,
            design::ACCENT,
            copy::STAMP_LIVE,
        )
    };
    div()
        .px_1()
        .py(px(1.))
        .bg(rgb(bg))
        .border_1()
        .border_color(rgb(border))
        .font_family(design::font_mono())
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(fg))
        .whitespace_nowrap()
        .child(format!("{glyph} {label}"))
}
