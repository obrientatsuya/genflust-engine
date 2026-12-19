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
        .rounded(px(6.))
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
                .child(design::section_header("Pending changes", None))
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_FAINT))
                        .child(format!(
                            "{} unsaved | Save writes TOML atomically",
                            diff.len()
                        )),
                ),
        );
    if diff.is_empty() {
        return panel.child(
            div()
                .px_1()
                .text_xs()
                .text_color(rgb(design::TEXT_MUTED))
                .child("Document matches disk. Edits stay staged until Save."),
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
                    .child(format!("{old} -> {new}")),
            )
    });
    panel.child(div().flex().flex_col().children(rows))
}
