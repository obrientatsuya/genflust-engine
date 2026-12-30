//! Live View right rail: current agent cue and the chronological activity feed
//! (latest first), row-clickable for timeline selection and click markers.
use gpui::{
    Context, Div, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb,
};

use super::design;
use super::live_feed_row::{clip, feed_row, tone_bg, tone_color, tone_of};
use super::live_view::LiveView;
use crate::design_copy as copy;

pub(super) fn right_rail(view: &LiveView, cx: &mut Context<LiveView>) -> impl IntoElement {
    let mut rail = div()
        .id("live-right")
        .flex()
        .flex_col()
        .w(px(284.))
        .h_full()
        .min_h(px(0.))
        .flex_shrink_0()
        .p_3()
        .gap_3()
        .bg(rgb(design::PANEL))
        .border_l_1()
        .border_color(rgb(design::BORDER));
    rail = rail.child(design::section_header(
        copy::AGENT,
        Some(format!("{} {}", view.actions.len(), copy::EVENTS)),
    ));
    rail = rail.child(now_block(view));
    rail = rail.child(design::divider());
    let mut rows = Vec::new();
    for (index, action) in view.actions.iter().enumerate().rev().take(80) {
        rows.push(feed_row(view, index, action, cx));
    }
    let list = if rows.is_empty() {
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .p_2()
            .child(design::ascii_art(
                crate::design_ascii::EMPTY_LIVE,
                design::TEXT_MUTED,
            ))
            .child(
                design::icon_button(
                    "live-empty-step",
                    design::Icon::Hourglass,
                    copy::STEP,
                    design::ButtonKind::Primary,
                )
                .on_click(cx.listener(|this: &mut LiveView, _, _, cx| this.step(cx))),
            )
    } else {
        div().flex().flex_col().gap(px(2.)).children(rows)
    };
    rail.child(
        div()
            .id("live-feed-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .child(list),
    )
}

fn now_block(view: &LiveView) -> Div {
    match view.actions.last() {
        None => div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .w_full()
            .flex_shrink_0()
            .p_2()
            .bg(rgb(design::SURFACE))
            .border_1()
            .border_color(rgb(design::BORDER))
            .child(design::status_dot(design::Tone::Neutral))
            .child(
                div()
                    .text_lg()
                    .font_family(design::font_display())
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(design::TEXT))
                    .child(format!("{} {}", copy::STAMP_INFO, copy::IDLE)),
            ),
        Some(action) => {
            let color = tone_color(action);
            let mut block = div()
                .flex()
                .flex_col()
                .gap_1()
                .w_full()
                .flex_shrink_0()
                .p_2()
                .bg(rgb(tone_bg(action)))
                .border_1()
                .border_color(rgb(design::tone_colors(tone_of(action)).1))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .w_full()
                        .child(
                            div()
                                .text_xs()
                                .font_family(design::font_mono())
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(color))
                                .child(format!(
                                    "{} / {}",
                                    crate::design_copy::NOW,
                                    action.verb().to_uppercase()
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_family(design::font_mono())
                                .text_color(rgb(design::TEXT_FAINT))
                                .child(format!(
                                    "{} {}{}",
                                    crate::design_copy::TICK,
                                    action.tick,
                                    if action.window.is_empty() {
                                        String::new()
                                    } else {
                                        format!(" | {}", action.window)
                                    }
                                )),
                        ),
                );
            let headline = if action.target.is_empty() {
                clip(&action.detail, 60)
            } else {
                clip(&action.target, 60)
            };
            block = block.child(
                div()
                    .text_lg()
                    .font_family(design::font_display())
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(design::TEXT))
                    .truncate()
                    .child(headline),
            );
            if !action.target.is_empty() {
                block = block.child(
                    div()
                        .text_xs()
                        .text_color(rgb(design::TEXT_MUTED))
                        .child(clip(&action.detail, 120)),
                );
            }
            block
        }
    }
}
