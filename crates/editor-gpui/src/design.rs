//! SCRIPTORIUM design system for the GPUI shell: black shell, vellum paper,
//! ASCII rules and RPG Awesome icons. Tokens come from `design_tokens.rs`;
//! this module only adds the GPUI font helpers and the button/keycap
//! primitives shared by every surface.
use gpui::{
    Div, FontWeight, ParentElement, SharedString, Stateful, Styled, div, prelude::*, px, rgb,
};

use crate::design_icons::ICON_FONT_FAMILY;
pub use crate::design_icons::Icon;

pub use crate::design_tokens::*;

pub use crate::design_cells::{field_row, meter, metric_cell, metric_strip, status_dot};
pub use crate::design_shell::{
    app_bar, ascii_art, brand_mark, footer_bar, keycap_dark, rail_header, rail_panel,
};
pub use crate::design_widgets::{
    Tone, badge, divider, divider_heavy, panel_card, section_header, tag, tone_colors,
};

pub fn font_ui() -> SharedString {
    font_mono()
}

/// Condensed DIN-style caps for titles, labels and brand.
pub fn font_display() -> SharedString {
    if cfg!(target_os = "windows") {
        "Bahnschrift".into()
    } else if cfg!(target_os = "macos") {
        "Avenir Next Condensed".into()
    } else {
        "DejaVu Sans".into()
    }
}

/// Monospace voice of the scriptorium: data, paths, labels and ASCII art.
pub fn font_mono() -> SharedString {
    if cfg!(target_os = "windows") {
        "Consolas".into()
    } else if cfg!(target_os = "macos") {
        "Menlo".into()
    } else {
        "DejaVu Sans Mono".into()
    }
}

/// RPG Awesome family, registered once before any window opens.
pub fn font_icon() -> SharedString {
    ICON_FONT_FAMILY.into()
}

/// Icon glyph span in the RPG Awesome family.
pub fn icon_glyph(icon: Icon, color: u32) -> Div {
    div()
        .flex_shrink_0()
        .font_family(font_icon())
        .text_color(rgb(color))
        .child(icon.glyph().to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    /// Outlined control for the black programme bar.
    OnDark,
    /// Inverted white primary control for the black programme bar.
    OnDarkPrimary,
}

fn button_look(kind: ButtonKind) -> (u32, u32, u32, u32) {
    match kind {
        ButtonKind::Primary => (ACCENT, ACCENT_TEXT, ACCENT, ACCENT_HOVER),
        ButtonKind::Secondary => (PANEL, TEXT, BORDER_STRONG, SURFACE),
        ButtonKind::Ghost => (SURFACE, TEXT_MUTED, BORDER, HOVER),
        ButtonKind::OnDark => (INK_RAIL, INK_TEXT, INK_LINE, INK_HOVER),
        ButtonKind::OnDarkPrimary => (GOLD, GOLD_TEXT, GOLD, GOLD_HOVER),
    }
}

fn button_frame(id: impl Into<gpui::ElementId>, kind: ButtonKind) -> Stateful<Div> {
    let (bg, fg, border, hover) = button_look(kind);
    div()
        .id(id.into())
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1()
        .h(px(26.))
        .px_2()
        .cursor_pointer()
        .bg(rgb(bg))
        .hover(move |style| style.bg(rgb(hover)))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .text_xs()
        .font_family(font_mono())
        .font_weight(
            if matches!(kind, ButtonKind::Primary | ButtonKind::OnDarkPrimary) {
                FontWeight::BOLD
            } else {
                FontWeight::NORMAL
            },
        )
}

/// Square-cornered button: Primary is an inverted ink block, Secondary a 1px
/// outline, Ghost quiet, OnDark/OnDarkPrimary for the black programme bar.
pub fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<String>,
    kind: ButtonKind,
) -> Stateful<Div> {
    button_frame(id, kind).child(label.into())
}

/// Button with an RPG Awesome glyph before the label (never icon alone).
pub fn icon_button(
    id: impl Into<gpui::ElementId>,
    icon: Icon,
    label: impl Into<String>,
    kind: ButtonKind,
) -> Stateful<Div> {
    let (_, fg, _, _) = button_look(kind);
    button_frame(id, kind)
        .child(icon_glyph(icon, fg))
        .child(label.into())
}

/// Small physical keycap framed with the ASCII brackets `[ ]`.
pub fn keycap(label: impl Into<String>) -> Div {
    div()
        .px_1()
        .py(px(1.))
        .bg(rgb(BG))
        .border_1()
        .border_color(rgb(BORDER))
        .text_xs()
        .font_family(font_mono())
        .text_color(rgb(TEXT_MUTED))
        .child(format!(
            "{}{}{}",
            crate::design_ascii::KEY_BRACKET_L,
            label.into(),
            crate::design_ascii::KEY_BRACKET_R
        ))
}
