//! Shared GPUI design system for every editor surface (UI/UX Pro Max + Linear/Zed).
use gpui::{
    Background, Div, FontWeight, ParentElement, Stateful, Styled, div, linear_color_stop,
    linear_gradient, prelude::*, px, relative, rgb,
};

// Core surfaces (deep space → obsidian → elevated glass).
pub const BG: u32 = 0x07080D;
pub const PANEL: u32 = 0x0C0F17;
pub const SURFACE: u32 = 0x121722;
pub const ELEVATED: u32 = 0x1B2233;
pub const HOVER: u32 = 0x232C42;
pub const BORDER: u32 = 0x222A3D;
pub const BORDER_STRONG: u32 = 0x35415C;

// Typography.
pub const TEXT: u32 = 0xF5F7FF;
pub const TEXT_MUTED: u32 = 0xA8B1C8;
pub const TEXT_FAINT: u32 = 0x707B96;

// Brand + semantic neon accents.
pub const ACCENT: u32 = 0x7C5CFF;
pub const ACCENT_HOVER: u32 = 0x927AFF;
pub const ACCENT_TEXT: u32 = 0xFFFFFF;
pub const CYAN: u32 = 0x2DE2E6;
pub const PINK: u32 = 0xFF4ECD;
pub const LIME: u32 = 0xB6FF3B;
pub const OK: u32 = 0x2EE6A6;
pub const ERR: u32 = 0xFF4D6D;
pub const WARN: u32 = 0xFFC857;
pub const INFO: u32 = 0x4CC9F0;
pub const PURPLE: u32 = 0xA78BFA;

pub const SIDEBAR_W: f32 = 228.0;
pub const INSPECTOR_W: f32 = 286.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
}

/// Diagonal gradient helper for headers, hero bars and highlight cards.
pub fn gradient(angle: f32, from: u32, to: u32) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(rgb(from), 0.0),
        linear_color_stop(rgb(to), 1.0),
    )
}

/// One clear primary action per toolbar; secondary supports it, ghost recedes.
/// Primary uses the electric violet accent with hover lift; secondary is a
/// layered surface; ghost is quiet until hovered.
pub fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<String>,
    kind: ButtonKind,
) -> Stateful<Div> {
    let (bg, fg, border, hover) = match kind {
        ButtonKind::Primary => (ACCENT, ACCENT_TEXT, ACCENT_HOVER, ACCENT_HOVER),
        ButtonKind::Secondary => (ELEVATED, TEXT, BORDER_STRONG, HOVER),
        ButtonKind::Ghost => (SURFACE, TEXT_MUTED, BORDER, HOVER),
    };
    div()
        .id(id.into())
        .px_2()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .bg(rgb(bg))
        .hover(move |style| style.bg(rgb(hover)))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .text_sm()
        .font_weight(if kind == ButtonKind::Primary {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        })
        .child(label.into())
}

/// Compact semantic pill: colour + text (never colour alone).
pub fn badge(label: impl Into<String>, color: u32) -> Div {
    div()
        .px_1()
        .py_1()
        .rounded_sm()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(color))
        .text_color(rgb(color))
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .child(label.into())
}

/// Small uppercase section label with optional right-side meta.
pub fn section_header(title: impl Into<String>, meta: Option<String>) -> Div {
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(TEXT_MUTED))
                .child(title.into().to_uppercase()),
        );
    if let Some(meta) = meta {
        row = row.child(div().text_xs().text_color(rgb(TEXT_FAINT)).child(meta));
    }
    row
}

/// Elevated glass-like card with a subtle top highlight strip.
pub fn panel_card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_lg()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
}

/// KPI tile with a faint label and a bold tabular-feeling value.
pub fn kpi(label: impl Into<String>, value: impl Into<String>, color: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .px_2()
        .py_2()
        .rounded_md()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(TEXT_FAINT))
                .child(label.into().to_uppercase()),
        )
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(color))
                .child(value.into()),
        )
}

/// Wide hero KPI used in the top command strip.
pub fn hero_kpi(
    label: impl Into<String>,
    value: impl Into<String>,
    suffix: &str,
    color: u32,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .px_3()
        .py_2()
        .min_w(px(92.))
        .rounded_lg()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .child(div().w(px(6.)).h(px(6.)).rounded_sm().bg(rgb(color)))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(TEXT_FAINT))
                        .child(label.into().to_uppercase()),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_baseline()
                .gap_1()
                .child(
                    div()
                        .text_2xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(TEXT))
                        .child(value.into()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(color))
                        .child(suffix.to_string()),
                ),
        )
}

/// Empty state that always shows the next concrete action (never a dead screen).
pub fn empty_state(title: impl Into<String>, next_action: impl Into<String>) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .p_4()
        .w_full()
        .rounded_lg()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER_STRONG))
        .child(div().text_xl().text_color(rgb(ACCENT)).child("◇"))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(TEXT))
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child(next_action.into()),
        )
}

/// Compact label/value row used in property rails.
pub fn field_row(label: impl Into<String>, value: impl Into<String>, color: u32) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .w_full()
        .px_2()
        .py_1()
        .rounded_md()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child(label.into()),
        )
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(color))
                .child(value.into()),
        )
}

/// Thin neon meter used for budgets/limits.
pub fn meter(ratio: f32, color: u32) -> Div {
    let pct = (ratio.clamp(0.0, 1.0) * 100.0).round() / 100.0;
    div()
        .h(px(4.))
        .w_full()
        .rounded_sm()
        .bg(rgb(ELEVATED))
        .child(div().h(px(4.)).w(relative(pct)).rounded_sm().bg(rgb(color)))
}

pub fn divider() -> Div {
    div().h(px(1.)).w_full().bg(rgb(BORDER))
}

/// Small live-status dot with a soft-looking ring (used in headers/footer).
pub fn status_dot(color: u32) -> Div {
    div().w(px(7.)).h(px(7.)).rounded_sm().bg(rgb(color))
}
