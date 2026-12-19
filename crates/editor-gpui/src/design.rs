//! Exposure-sheet design system: ink-blue equipment shell, cool cel-paper
//! work ground, signal-orange action cell and monospaced frame metrics.
//! One source for the sprite editor, VFX editor and Live View surfaces.
use gpui::{
    Div, FontWeight, ParentElement, SharedString, Stateful, Styled, div, prelude::*, px, rgb,
};

// Ink-blue equipment shell: top bars and left rails.
pub const INK: u32 = 0x132A46;
pub const INK_DEEP: u32 = 0x0D1E33;
pub const INK_RAIL: u32 = 0x183252;
pub const INK_HOVER: u32 = 0x24466C;
pub const INK_LINE: u32 = 0x31557C;
pub const INK_TEXT: u32 = 0xF2F7FB;
pub const INK_MUTED: u32 = 0xB5C8D9;
pub const INK_FAINT: u32 = 0x93ADC3;

// Backlit cel-paper work surfaces.
pub const BG: u32 = 0xEDF2F5;
pub const PANEL: u32 = 0xFFFFFF;
pub const SURFACE: u32 = 0xF4F8FA;
pub const ELEVATED: u32 = 0xE3EBF0;
pub const HOVER: u32 = 0xE0E9EF;
pub const BORDER: u32 = 0xCFDBE3;
pub const BORDER_STRONG: u32 = 0x9FB4C3;

// Graphite ink.
pub const TEXT: u32 = 0x102133;
pub const TEXT_MUTED: u32 = 0x455C70;
pub const TEXT_FAINT: u32 = 0x52697D;

// Signal orange: primary action, active frame cell, selection.
pub const ACCENT: u32 = 0xC84516;
pub const ACCENT_HOVER: u32 = 0xA5360F;
pub const ACCENT_TEXT: u32 = 0xFFFFFF;
// Pegbar gold: highlights that sit on the navy shell.
pub const GOLD: u32 = 0xF5B942;
pub const GOLD_HOVER: u32 = 0xFFCE6B;
pub const GOLD_TEXT: u32 = 0x132A46;
// Bright cel cyan for selection brackets and click rings over the dark stage.
pub const MARKER: u32 = 0x66D9F2;

// Semantic foregrounds and cool tints (small labels/blocks only).
pub const OK: u32 = 0x1F6B4A;
pub const ERR: u32 = 0xB0323C;
pub const WARN: u32 = 0x855600;
pub const INFO: u32 = 0x1B5E9C;
pub const OK_BG: u32 = 0xDFF2E8;
pub const ERR_BG: u32 = 0xFBE3E6;
pub const WARN_BG: u32 = 0xFCEFCB;
pub const INFO_BG: u32 = 0xDDEBFA;

pub const SIDEBAR_W: f32 = 212.0;
pub const INSPECTOR_W: f32 = 286.0;
/// Preferred native window sizes; clamped to the display work area on open.
pub const WINDOW_W: f32 = 1280.0;
pub const WINDOW_H: f32 = 760.0;

pub use crate::design_shell::{
    app_bar, brand_mark, footer_bar, keycap_dark, rail_header, rail_panel,
};
pub use crate::design_widgets::{
    Tone, badge, divider, field_row, meter, metric_cell, metric_strip, panel_card, section_header,
    status_dot, tag,
};

pub fn font_ui() -> SharedString {
    ".SystemUIFont".into()
}

/// Condensed DIN-style display voice for titles, labels and brand.
pub fn font_display() -> SharedString {
    if cfg!(target_os = "windows") {
        "Bahnschrift".into()
    } else if cfg!(target_os = "macos") {
        "Avenir Next Condensed".into()
    } else {
        "DejaVu Sans".into()
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    /// Outlined control for the ink-blue app bar.
    OnDark,
    /// Pegbar-gold primary control for the ink-blue app bar.
    OnDarkPrimary,
}

/// Signal-orange primary, bordered secondary, quiet ghost; dark-shell
/// variants for the top bar. Flat, 4px corners, consistent 26px height.
pub fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<String>,
    kind: ButtonKind,
) -> Stateful<Div> {
    let (bg, fg, border, hover) = match kind {
        ButtonKind::Primary => (ACCENT, ACCENT_TEXT, ACCENT, ACCENT_HOVER),
        ButtonKind::Secondary => (PANEL, TEXT, BORDER_STRONG, SURFACE),
        ButtonKind::Ghost => (SURFACE, TEXT_MUTED, SURFACE, HOVER),
        ButtonKind::OnDark => (INK_RAIL, INK_TEXT, INK_LINE, INK_HOVER),
        ButtonKind::OnDarkPrimary => (GOLD, GOLD_TEXT, GOLD, GOLD_HOVER),
    };
    div()
        .id(id.into())
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .h(px(26.))
        .px_2()
        .rounded(px(4.))
        .cursor_pointer()
        .bg(rgb(bg))
        .hover(move |style| style.bg(rgb(hover)))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .text_xs()
        .font_family(font_display())
        .font_weight(
            if matches!(kind, ButtonKind::Primary | ButtonKind::OnDarkPrimary) {
                FontWeight::BOLD
            } else {
                FontWeight::NORMAL
            },
        )
        .child(label.into())
}

/// Small physical keycap for shortcuts on light surfaces.
pub fn keycap(label: impl Into<String>) -> Div {
    div()
        .px_1()
        .py(px(1.))
        .rounded(px(3.))
        .bg(rgb(BG))
        .border_1()
        .border_color(rgb(BORDER))
        .text_xs()
        .font_family(font_mono())
        .text_color(rgb(TEXT_MUTED))
        .child(label.into())
}
