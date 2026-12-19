//! Live View right rail: current agent cue and the chronological activity feed
//! (latest first), row-clickable for timeline selection and click markers.
use gpui::{
    Context, Div, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb,
};

use super::design;
use super::live_feed_row::{clip, feed_row, tone_bg, tone_color};
use super::live_view::LiveView;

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
    rail = rail.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .child(design::section_header("Agent", None))
            .child(
                div()
                    .text_xs()
                    .font_family(design::font_mono())
                    .text_color(rgb(design::TEXT_FAINT))
                    .child(format!("{} events", view.actions.len())),
            ),
    );
    rail = rail.child(now_block(view));
    rail = rail.child(design::divider());
    let mut rows = Vec::new();
    for (index, action) in view.actions.iter().enumerate().rev().take(80) {
        rows.push(feed_row(view, index, action, cx));
    }
    let list = if rows.is_empty() {
        div().child(
            div()
                .p_2()
                .text_xs()
                .text_color(rgb(design::TEXT_MUTED))
                .child("No actions yet. File edits, checks and trace events appear here."),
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
            .flex_col()
            .gap_1()
            .w_full()
            .flex_shrink_0()
            .p_2()
            .rounded(px(4.))
            .bg(rgb(design::SURFACE))
            .border_1()
            .border_color(rgb(design::BORDER))
            .child(
                div()
                    .text_lg()
                    .font_family(design::font_display())
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(design::TEXT))
                    .child("Waiting for the agent"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(design::TEXT_MUTED))
                    .child("Run a command or edit a file. Actions appear here."),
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
                .rounded(px(4.))
                .bg(rgb(tone_bg(action)))
                .border_1()
                .border_color(rgb(design::BORDER))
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
                                .child(format!("NOW / {}", action.verb().to_uppercase())),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_family(design::font_mono())
                                .text_color(rgb(design::TEXT_FAINT))
                                .child(format!(
                                    "tick {}{}",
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
