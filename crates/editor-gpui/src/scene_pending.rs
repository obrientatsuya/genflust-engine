//! Concrete pending-changes diff panel for the scene editor (unsaved TOML).
use editor_core::SceneDiffEntry;
use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};

use super::design;
pub(super) fn pending_panel(diff: &[SceneDiffEntry]) -> impl IntoElement {
    let panel = div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .p_2()
        .bg(rgb(design::PANEL))
        .border_1()
        .border_color(rgb(design::BORDER))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .child(design::section_header(
                    crate::design_copy::PENDING_CHANGES,
                    None,
                ))
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_FAINT))
                        .child(format!("{} {}", diff.len(), crate::design_copy::UNSAVED)),
                ),
        );
    if diff.is_empty() {
        return panel.child(
            div()
                .px_1()
                .child(design::tag(crate::design_copy::IN_SYNC, design::Tone::Ok)),
        );
    }
    let rows = diff.iter().take(14).map(|entry| {
        let old = entry.old.clone().unwrap_or_else(|| "-".into());
        let new = entry.new.clone().unwrap_or_else(|| "(removed)".into());
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_2()
            .w_full()
            .px_1()
            .py(px(3.))
            .border_b_1()
            .border_color(rgb(design::BORDER))
            .child(
                div()
                    .text_xs()
                    .font_family(design::font_mono())
                    .text_color(rgb(design::TEXT))
                    .truncate()
                    .child(format!(
                        "{}.{}.{}",
                        entry.entity, entry.component, entry.field
                    )),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .font_family(design::font_mono())
                    .text_color(rgb(design::WARN))
                    .child(crate::design_state::pending_row_text(&old, &new)),
            )
    });
    panel.child(div().flex().flex_col().children(rows))
}
