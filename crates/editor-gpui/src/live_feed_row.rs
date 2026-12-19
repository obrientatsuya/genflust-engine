//! Live View feed rows: tone-stamped verb/target/detail cells on a fixed grid.
use gpui::{Context, Div, FontWeight, ParentElement, Stateful, Styled, div, prelude::*, px, rgb};
use live::agent::AgentAction;

use super::design;
use super::live_view::LiveView;
pub(super) fn feed_row(
    view: &LiveView,
    index: usize,
    action: &AgentAction,
    cx: &mut Context<LiveView>,
) -> Stateful<Div> {
    let selected = view.selected_action == Some(index);
    let color = tone_color(action);
    let action_view = action.clone();
    let mut meta = div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .w_full()
        .child(
            div()
                .text_xs()
                .font_family(design::font_display())
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(color))
                .truncate()
                .child(action.verb().to_uppercase()),
        )
        .child(
            div()
                .ml_auto()
                .flex_shrink_0()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(design::TEXT_FAINT))
                .child(format!("t{}", action.tick)),
        );
    if !action.window.is_empty() {
        meta = meta.child(
            div()
                .flex_shrink_0()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(design::TEXT_FAINT))
                .child(format!("| {}", clip(&action.window, 10))),
        );
    }
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(1.))
        .flex_1()
        .min_w(px(0.))
        .child(meta);
    if !action.target.is_empty() {
        body = body.child(
            div()
                .text_sm()
                .font_family(design::font_display())
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(design::TEXT))
                .truncate()
                .child(clip(target_label(&action.target), 36)),
        );
    }
    if !action.detail.is_empty() {
        body = body.child(
            div()
                .text_xs()
                .text_color(rgb(design::TEXT_MUTED))
                .truncate()
                .child(clip(&action.detail, 56)),
        );
    }
    div()
        .id(("feed-row", index))
        .flex()
        .flex_row()
        .items_start()
        .gap_2()
        .w_full()
        .px_1()
        .py(px(4.))
        .rounded(px(3.))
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
        .child(
            div()
                .w(px(5.))
                .h(px(5.))
                .mt(px(5.))
                .flex_shrink_0()
                .bg(rgb(color)),
        )
        .child(body)
}

pub(super) fn tone_color(action: &AgentAction) -> u32 {
    match action.tone() {
        "ok" => design::OK,
        "error" => design::ERR,
        "change" => design::WARN,
        "new" => design::INFO,
        _ => design::TEXT_MUTED,
    }
}

pub(super) fn tone_bg(action: &AgentAction) -> u32 {
    match action.tone() {
        "ok" => design::OK_BG,
        "error" => design::ERR_BG,
        "change" => design::WARN_BG,
        "new" => design::INFO_BG,
        _ => design::SURFACE,
    }
}

pub(super) fn clip(text: &str, max: usize) -> String {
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
