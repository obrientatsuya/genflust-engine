//! Live View right rail: editorial "now" block and chronological agent
//! activity feed (latest first), clickable for timeline detail.
use gpui::{
    Context, Div, FontWeight, IntoElement, ParentElement, Stateful, Styled, div, prelude::*, px,
    rgb,
};
use live::agent::AgentAction;

use super::design;
use super::live_view::LiveView;

pub(super) fn right_rail(view: &LiveView, cx: &mut Context<LiveView>) -> impl IntoElement {
    let mut rail = div()
        .id("live-right")
        .flex()
        .flex_col()
        .w(px(300.))
        .h_full()
        .min_h(px(0.))
        .p_4()
        .gap_4()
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
    rail.child(
        div()
            .id("live-feed-scroll")
            .flex()
            .flex_col()
            .gap_1()
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .children(rows),
    )
}

fn now_block(view: &LiveView) -> Div {
    let block = div().flex().flex_row().gap_3().w_full();
    match view.actions.last() {
        None => block.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_lg()
                        .font_family(design::font_serif())
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Waiting for the agent"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(design::TEXT_MUTED))
                        .child("Run a command or edit a file. Actions appear here."),
                ),
        ),
        Some(action) => block
            .child(div().w(px(2.)).mt_1().mb_1().bg(rgb(tone_color(action))))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(design::font_mono())
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(tone_color(action)))
                                    .child(action.verb().to_uppercase()),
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
                                            format!(" | window {}", action.window)
                                        }
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .text_lg()
                            .font_family(design::font_serif())
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(design::TEXT))
                            .child(if action.target.is_empty() {
                                clip(&action.detail, 60)
                            } else {
                                clip(&action.target, 60)
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(design::TEXT_MUTED))
                            .child(clip(&action.detail, 120)),
                    ),
            ),
    }
}

fn feed_row(
    view: &LiveView,
    index: usize,
    action: &AgentAction,
    cx: &mut Context<LiveView>,
) -> Stateful<Div> {
    let selected = view.selected_action == Some(index);
    let color = tone_color(action);
    let action_view = action.clone();
    div()
        .id(("feed-row", index))
        .flex()
        .flex_row()
        .gap_2()
        .w_full()
        .px_1()
        .py_1()
        .rounded(px(4.))
        .cursor_pointer()
        .bg(rgb(if selected {
            design::ELEVATED
        } else {
            design::PANEL
        }))
        .hover(|style| style.bg(rgb(design::HOVER)))
        .on_click(cx.listener(move |this: &mut LiveView, _, _, cx| {
            this.selected_action = Some(index);
            if action_view.kind == "window_click"
                && let (Some(x), Some(y)) = (action_view.x, action_view.y)
                && (action_view.window.is_empty() || action_view.window == "game")
            {
                this.click_mark = Some((x, y));
                this.click_age = 0;
            }
            cx.notify();
        }))
        .child(div().w(px(2.)).bg(rgb(color)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.))
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(tone_color(action)))
                                .child(action.verb()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_family(design::font_mono())
                                .text_color(rgb(design::TEXT_MUTED))
                                .child(if action.target.is_empty() {
                                    String::new()
                                } else {
                                    format!("/ {}", clip(target_label(&action.target), 17))
                                }),
                        )
                        .child(
                            div()
                                .ml_auto()
                                .text_xs()
                                .font_family(design::font_mono())
                                .text_color(rgb(design::TEXT_FAINT))
                                .child(format!("t{}", action.tick)),
                        ),
                )
                .when(!action.target.is_empty(), |this| {
                    this.child(
                        div()
                            .text_xs()
                            .text_color(rgb(design::TEXT_MUTED))
                            .child(clip(&action.detail, 44)),
                    )
                }),
        )
}

fn tone_color(action: &AgentAction) -> u32 {
    match action.tone() {
        "ok" => design::OK,
        "error" => design::ERR,
        "change" => design::WARN,
        "new" => design::INFO,
        _ => design::TEXT_MUTED,
    }
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('~');
        out
    }
}

fn target_label(target: &str) -> &str {
    target.rsplit(['/', '\\']).next().unwrap_or(target)
}
