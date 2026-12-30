//! Quick reference card for the sprite editor: ASCII wordmark on top and
//! keycap + short verb lines (affordance before sentence).
use gpui::{Div, ParentElement, Styled, div, rgb};

use super::design;
use crate::design_copy as copy;

/// Quick reference card: keycap + short verb per line, ASCII wordmark on top.
pub(super) fn guide_panel() -> Div {
    let line = |key: &'static str, verb: &'static str| {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .child(design::keycap(key))
            .child(
                div()
                    .text_xs()
                    .font_family(design::font_mono())
                    .text_color(rgb(design::TEXT_MUTED))
                    .child(verb),
            )
    };
    design::panel_card()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap_1()
        .child(design::ascii_art(
            crate::design_ascii::WORDMARK,
            design::TEXT_FAINT,
        ))
        .child(design::section_header(
            crate::design_copy::QUICK_GUIDE,
            None,
        ))
        .child(line(copy::TOOL_KEYS, "Tools"))
        .child(line("Wheel", "Zoom"))
        .child(line("Middle", "Pan"))
        .child(line("F", copy::FRAMES_ONION))
        .child(line(copy::PLAY_PREVIEW, copy::RUNTIME_TIMING))
        .child(line(copy::ADD_COLOR, copy::UP_TO_255))
        .child(line("Ctrl+S", copy::SAVE_SPRITE))
}
