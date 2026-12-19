//! Ink-blue equipment shell widgets: programme bars, side rails, registration
//! mark and dark keycaps shared by every editor and Live View surface.
use gpui::{Div, FontWeight, ParentElement, Stateful, Styled, div, prelude::*, px, rgb};

use super::design::{
    BORDER, GOLD, INK, INK_DEEP, INK_FAINT, INK_LINE, INK_MUTED, INK_RAIL, INK_TEXT, PANEL,
    font_display, font_mono,
};
/// Registration mark: an outlined frame with a solid centre cell.
pub fn brand_mark(color: u32) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .w(px(18.))
        .h(px(18.))
        .rounded(px(2.))
        .border_1()
        .border_color(rgb(color))
        .child(div().w(px(6.)).h(px(6.)).bg(rgb(color)))
}

/// Ink-blue equipment bar shared by all three surfaces.
pub fn app_bar() -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .min_h(px(46.))
        .px_4()
        .py(px(8.))
        .gap_3()
        .flex_shrink_0()
        .bg(rgb(INK))
        .border_b_1()
        .border_color(rgb(INK_DEEP))
        .text_color(rgb(INK_TEXT))
}

/// Quiet light footer under every workbench.
pub fn footer_bar() -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .min_h(px(28.))
        .px_4()
        .py(px(4.))
        .gap_3()
        .flex_shrink_0()
        .bg(rgb(PANEL))
        .border_t_1()
        .border_color(rgb(BORDER))
        .text_xs()
}

/// Ink-blue side rail shared by the editor and Live View workbenches.
pub fn rail_panel(width: f32) -> Stateful<Div> {
    div()
        .id("sheet-rail")
        .flex()
        .flex_col()
        .w(px(width))
        .h_full()
        .p_3()
        .gap_3()
        .flex_shrink_0()
        .overflow_y_scroll()
        .bg(rgb(INK_RAIL))
        .border_r_1()
        .border_color(rgb(INK_DEEP))
        .text_color(rgb(INK_TEXT))
        .text_sm()
}

/// Section label on the ink-blue rail: pale label + optional mono meta.
pub fn rail_header(title: impl Into<String>, meta: Option<String>) -> Div {
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .child(div().w(px(5.)).h(px(5.)).bg(rgb(GOLD)))
                .child(
                    div()
                        .text_xs()
                        .font_family(font_display())
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(INK_MUTED))
                        .child(title.into().to_uppercase()),
                ),
        );
    if let Some(meta) = meta {
        row = row.child(
            div()
                .text_xs()
                .font_family(font_mono())
                .text_color(rgb(INK_FAINT))
                .child(meta),
        );
    }
    row
}

/// Compact keycap for the ink-blue shell.
pub fn keycap_dark(label: impl Into<String>) -> Div {
    div()
        .px_1()
        .py(px(1.))
        .rounded(px(3.))
        .bg(rgb(INK_DEEP))
        .border_1()
        .border_color(rgb(INK_LINE))
        .text_xs()
        .font_family(font_mono())
        .text_color(rgb(INK_MUTED))
        .child(label.into())
}
