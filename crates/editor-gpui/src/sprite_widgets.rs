//! Small form controls shared by the sprite workbench panels.
use gpui::{Div, ParentElement, Stateful, Styled, div, prelude::*, px, rgb};

use super::design;

pub(super) fn text_field(
    id: (&'static str, usize),
    value: &str,
    placeholder: &str,
    focused: bool,
    width: f32,
) -> Stateful<Div> {
    let (shown, color) = if focused {
        (format!("{value}|"), design::TEXT)
    } else if value.is_empty() {
        (placeholder.to_string(), design::TEXT_FAINT)
    } else {
        (value.to_string(), design::TEXT)
    };
    div()
        .id(id)
        .w(px(width))
        .px_2()
        .py_1()
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(if focused {
            design::TEXT
        } else {
            design::BORDER_STRONG
        }))
        .bg(rgb(design::SURFACE))
        .font_family(design::font_mono())
        .text_xs()
        .text_color(rgb(color))
        .cursor_pointer()
        .child(shown)
}

pub(super) fn label(text: impl Into<String>) -> Div {
    div()
        .text_xs()
        .font_family(design::font_mono())
        .text_color(rgb(design::TEXT_MUTED))
        .child(text.into())
}

pub(super) fn session_colors(session: &editor_core::EditSession) -> Vec<u32> {
    session
        .doc
        .palette
        .colors
        .iter()
        .map(|c| (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b))
        .collect()
}

pub(super) fn hint(text: impl Into<String>) -> Div {
    div()
        .text_xs()
        .text_color(rgb(design::TEXT_FAINT))
        .child(text.into())
}
