//! Live View feed rows: tone-stamped verb/target/detail cells on a fixed grid.
use gpui::{Context, Div, FontWeight, ParentElement, Stateful, Styled, div, prelude::*, px, rgb};
use live::agent::AgentAction;

use super::design;
use super::live_view::LiveView;

/// Tone of an agent action; drives a glyph stamp, never colour alone.
pub(super) fn tone_of(action: &AgentAction) -> design::Tone {
    match action.tone() {
        "ok" => design::Tone::Ok,
        "error" => design::Tone::Err,
        "change" => design::Tone::Change,
        "new" => design::Tone::Info,
        _ => design::Tone::Neutral,
    }
}

pub(super) fn feed_row(
    view: &LiveView,
    index: usize,
    action: &AgentAction,
    cx: &mut Context<LiveView>,
) -> Stateful<Div> {
    let selected = view.selected_action == Some(index);
    let ink = if selected {
        design::ACCENT_TEXT
    } else {
        design::TEXT
    };
    let action_view = action.clone();
    let mut meta = div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .w_full()
        .child(design::tag(action.verb().to_uppercase(), tone_of(action)))
        .child(
            div()
                .ml_auto()
                .flex_shrink_0()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(if selected {
                    design::ACCENT_TEXT
                } else {
                    design::TEXT_FAINT
                }))
                .child(format!("t{}", action.tick)),
        );
    if !action.window.is_empty() {
        meta = meta.child(
            div()
                .flex_shrink_0()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(if selected {
                    design::ACCENT_TEXT
                } else {
                    design::TEXT_FAINT
                }))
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
                .text_color(rgb(ink))
                .truncate()
                .child(clip(target_label(&action.target), 36)),
        );
    }
    if !action.detail.is_empty() {
        body = body.child(
            div()
                .text_xs()
                .text_color(rgb(if selected {
                    design::ACCENT_TEXT
                } else {
                    design::TEXT_MUTED
                }))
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
        .cursor_pointer()
        .bg(rgb(if selected {
            design::ACCENT
        } else {
            design::PANEL
        }))
        .hover(|style| {
            style.bg(rgb(if selected {
                design::ACCENT_HOVER
            } else {
                design::HOVER
            }))
        })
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
                .flex_shrink_0()
                .font_family(design::font_mono())
                .text_xs()
                .text_color(rgb(if selected {
                    design::ACCENT_TEXT
                } else {
                    design::TEXT_FAINT
                }))
                .child(if selected {
                    crate::design_copy::SELECT_PREFIX
                } else {
                    " "
                }),
        )
        .child(body)
}

pub(super) fn tone_color(action: &AgentAction) -> u32 {
    match tone_of(action) {
        design::Tone::Neutral => design::TEXT_MUTED,
        tone => design::tone_colors(tone).1,
    }
}

pub(super) fn tone_bg(action: &AgentAction) -> u32 {
    design::tone_colors(tone_of(action)).0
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
