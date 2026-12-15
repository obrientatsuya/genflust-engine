//! Shared minimalist monochrome design system (warm paper, ink, semantic
//! pastels only). One source for editor and Live View surfaces.
use gpui::{
    Div, FontWeight, ParentElement, SharedString, Stateful, Styled, div, prelude::*, px, rgb,
};

// Warm monochrome surfaces.
pub const BG: u32 = 0xF7F6F3;
pub const PANEL: u32 = 0xFFFFFF;
pub const SURFACE: u32 = 0xFBFBFA;
pub const ELEVATED: u32 = 0xF1EFEA;
pub const HOVER: u32 = 0xEDEBE6;
pub const BORDER: u32 = 0xEAEAEA;
pub const BORDER_STRONG: u32 = 0xD9D6CF;

// Ink.
pub const TEXT: u32 = 0x111111;
pub const TEXT_MUTED: u32 = 0x787774;
pub const TEXT_FAINT: u32 = 0x9B9893;

// Monochrome primary + semantic foregrounds.
pub const ACCENT: u32 = 0x111111;
pub const ACCENT_HOVER: u32 = 0x333333;
pub const ACCENT_TEXT: u32 = 0xFFFFFF;
pub const OK: u32 = 0x346538;
pub const ERR: u32 = 0x9F2F2D;
pub const WARN: u32 = 0x956400;
pub const INFO: u32 = 0x1F6C9F;

// Semantic pastel backgrounds (small tags/blocks only).
pub const OK_BG: u32 = 0xEDF3EC;
pub const ERR_BG: u32 = 0xFDEBEC;
pub const WARN_BG: u32 = 0xFBF3DB;
pub const INFO_BG: u32 = 0xE1F3FE;

pub const SIDEBAR_W: f32 = 236.0;
pub const INSPECTOR_W: f32 = 300.0;

pub use crate::design_widgets::{
    Tone, badge, divider, empty_state, field_row, hero_kpi, meter, panel_card, section_header,
    status_dot, tag,
};

pub fn font_ui() -> SharedString {
    ".SystemUIFont".into()
}

pub fn font_mono() -> SharedString {
    if cfg!(target_os = "windows") {
        "Consolas".into()
    } else if cfg!(target_os = "macos") {
        "Menlo".into()
    } else {
        "DejaVu Sans Mono".into()
    }
}

pub fn font_serif() -> SharedString {
    if cfg!(any(target_os = "windows", target_os = "macos")) {
        "Georgia".into()
    } else {
        "DejaVu Serif".into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
}

/// Solid ink primary, bordered secondary, quiet ghost. Flat, 5px corners.
pub fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<String>,
    kind: ButtonKind,
) -> Stateful<Div> {
    let (bg, fg, border, hover) = match kind {
        ButtonKind::Primary => (ACCENT, ACCENT_TEXT, ACCENT, ACCENT_HOVER),
        ButtonKind::Secondary => (PANEL, TEXT, BORDER_STRONG, SURFACE),
        ButtonKind::Ghost => (SURFACE, TEXT_MUTED, SURFACE, HOVER),
    };
    div()
        .id(id.into())
        .px_2()
        .py_1()
        .rounded(px(5.))
        .cursor_pointer()
        .bg(rgb(bg))
        .hover(move |style| style.bg(rgb(hover)))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .text_sm()
        .font_family(font_ui())
        .font_weight(if kind == ButtonKind::Primary {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .child(label.into())
}

/// Small physical keycap for shortcuts.
pub fn keycap(label: impl Into<String>) -> Div {
    div()
        .px_1()
        .py(px(1.))
        .rounded(px(4.))
        .bg(rgb(BG))
        .border_1()
        .border_color(rgb(BORDER))
        .text_xs()
        .font_family(font_mono())
        .text_color(rgb(TEXT_MUTED))
        .child(label.into())
}
