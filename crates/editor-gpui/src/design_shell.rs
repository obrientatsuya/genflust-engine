//! SCRIPTORIUM shell widgets: black programme bars, rails, ASCII cartouche
//! brand mark, ruled rail headers and bracketed dark keycaps.
use gpui::{Div, FontWeight, ParentElement, Stateful, Styled, div, prelude::*, px, rgb};

use crate::design_copy::RAIL_MARKER;
use crate::design_icons::Icon;

use super::design::{
    BORDER, INK, INK_FAINT, INK_LINE, INK_MUTED, INK_RAIL, INK_TEXT, PANEL, font_display,
    font_mono, icon_glyph,
};

/// Brand mark: RPG Awesome rune glyph plus the ASCII cartouche wordmark.
pub fn brand_mark(color: u32) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .flex_shrink_0()
        .child(icon_glyph(Icon::RuneStone, color))
        .child(
            div()
                .font_family(font_mono())
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(color))
                .whitespace_nowrap()
                .child(crate::design_ascii::BRAND_CARTOUCHE),
        )
}

/// Black programme bar shared by every surface.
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
        .border_color(rgb(INK_LINE))
        .text_color(rgb(INK_TEXT))
}

/// Vellum footer under every workbench, separated by a hairline.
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

/// Black side rail shared by the editor and Live View workbenches.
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
        .border_color(rgb(INK_LINE))
        .text_color(rgb(INK_TEXT))
        .text_sm()
}

/// Muted rail rule with the ASCII marker and icon before the caps title.
pub fn rail_header(icon: Icon, title: impl Into<String>, meta: Option<String>) -> Div {
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .w_full()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .min_w(px(0.))
                .child(
                    div()
                        .font_family(font_mono())
                        .text_xs()
                        .text_color(rgb(INK_FAINT))
                        .child(RAIL_MARKER),
                )
                .child(icon_glyph(icon, INK_MUTED))
                .child(
                    div()
                        .font_family(font_display())
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(INK_MUTED))
                        .child(title.into().to_uppercase()),
                ),
        );
    if let Some(meta) = meta {
        row = row.child(
            div()
                .flex_shrink_0()
                .text_xs()
                .font_family(font_mono())
                .text_color(rgb(INK_FAINT))
                .child(meta),
        );
    }
    row
}

/// Bracketed keycap for the black shell.
pub fn keycap_dark(label: impl Into<String>) -> Div {
    div()
        .px_1()
        .py(px(1.))
        .bg(rgb(INK))
        .border_1()
        .border_color(rgb(INK_LINE))
        .text_xs()
        .font_family(font_mono())
        .text_color(rgb(INK_MUTED))
        .child(format!(
            "{}{}{}",
            crate::design_ascii::KEY_BRACKET_L,
            label.into(),
            crate::design_ascii::KEY_BRACKET_R
        ))
}

/// Multi-line ASCII art block rendered line by line in the mono voice.
pub fn ascii_art(art: &str, color: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .font_family(font_mono())
        .text_size(px(9.))
        .text_color(rgb(color))
        .children(
            art.lines()
                .map(|line| div().whitespace_nowrap().child(line.to_string())),
        )
}
