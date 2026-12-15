//! Minimalist monochrome widgets shared by editor and Live View.
use gpui::{Div, FontWeight, ParentElement, Styled, div, px, relative, rgb};

use super::design::{
    ACCENT, BORDER, ELEVATED, ERR, ERR_BG, INFO, INFO_BG, OK, OK_BG, PANEL, SURFACE, TEXT,
    TEXT_FAINT, TEXT_MUTED, WARN, WARN_BG, font_mono, font_ui,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Ok,
    Err,
    Warn,
    Info,
}

pub fn tone_colors(tone: Tone) -> (u32, u32) {
    match tone {
        Tone::Neutral => (ELEVATED, TEXT_MUTED),
        Tone::Ok => (OK_BG, OK),
        Tone::Err => (ERR_BG, ERR),
        Tone::Warn => (WARN_BG, WARN),
        Tone::Info => (INFO_BG, INFO),
    }
}

/// Semantic text tag: pastel background + matching ink, never colour alone.
pub fn tag(label: impl Into<String>, tone: Tone) -> Div {
    let (bg, fg) = tone_colors(tone);
    div()
        .px_1()
        .py(px(1.))
        .rounded_full()
        .bg(rgb(bg))
        .text_xs()
        .font_family(font_ui())
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(fg))
        .child(label.into())
}

/// Compatibility badge: maps semantic foreground colours to pastel tags.
pub fn badge(label: impl Into<String>, color: u32) -> Div {
    let tone = match color {
        OK => Tone::Ok,
        ERR => Tone::Err,
        WARN => Tone::Warn,
        INFO => Tone::Info,
        _ => Tone::Neutral,
    };
    if tone == Tone::Neutral {
        let (bg, fg) = tone_colors(tone);
        return div()
            .px_1()
            .py(px(1.))
            .rounded_full()
            .bg(rgb(bg))
            .text_xs()
            .font_family(font_ui())
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(if color == TEXT || color == ACCENT {
                TEXT
            } else {
                fg
            }))
            .child(label.into());
    }
    tag(label, tone)
}

/// Small uppercase mono section label with optional muted meta.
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
                .font_family(font_mono())
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(TEXT_MUTED))
                .child(title.into().to_uppercase()),
        );
    if let Some(meta) = meta {
        row = row.child(
            div()
                .text_xs()
                .font_family(font_mono())
                .text_color(rgb(TEXT_FAINT))
                .child(meta),
        );
    }
    row
}

/// Flat white card: 1px hairline border, 8px radius, no shadow/gradient.
pub fn panel_card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(px(8.))
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
}

/// Editorial metric: label, large ink value, muted suffix.
pub fn hero_kpi(
    label: impl Into<String>,
    value: impl Into<String>,
    suffix: &str,
    color: u32,
) -> Div {
    let suffix_color = match color {
        OK => OK,
        ERR => ERR,
        WARN => WARN,
        INFO => INFO,
        _ => TEXT_MUTED,
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .px_3()
        .py_2()
        .min_w(px(88.))
        .rounded(px(8.))
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_xs()
                .font_family(font_mono())
                .text_color(rgb(TEXT_FAINT))
                .child(label.into().to_uppercase()),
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
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(TEXT))
                        .child(value.into()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(suffix_color))
                        .child(suffix.to_string()),
                ),
        )
}

/// Empty state that names the next concrete action; no decorative symbol.
pub fn empty_state(title: impl Into<String>, next_action: impl Into<String>) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap_1()
        .p_3()
        .w_full()
        .rounded(px(8.))
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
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

/// Plain label/value row separated by a hairline (no nested box).
pub fn field_row(label: impl Into<String>, value: impl Into<String>, color: u32) -> Div {
    let value_color = match color {
        OK => OK,
        ERR => ERR,
        WARN => WARN,
        INFO => INFO,
        TEXT => TEXT,
        _ => TEXT_MUTED,
    };
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .w_full()
        .px_1()
        .py(px(5.))
        .border_b_1()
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
                .font_family(font_mono())
                .text_color(rgb(value_color))
                .child(value.into()),
        )
}

/// Thin meter: ink/semantic fill on a light hairline track.
pub fn meter(ratio: f32, color: u32) -> Div {
    let pct = (ratio.clamp(0.0, 1.0) * 100.0).round() / 100.0;
    let fill = match color {
        OK => OK,
        ERR => ERR,
        WARN => WARN,
        INFO => INFO,
        _ => ACCENT,
    };
    div()
        .h(px(2.))
        .w_full()
        .rounded_full()
        .bg(rgb(ELEVATED))
        .child(
            div()
                .h(px(2.))
                .w(relative(pct))
                .rounded_full()
                .bg(rgb(fill)),
        )
}

pub fn divider() -> Div {
    div().h(px(1.)).w_full().bg(rgb(BORDER))
}

/// Small status dot; always paired with a text label.
pub fn status_dot(color: u32) -> Div {
    let fill = match color {
        OK => OK,
        ERR => ERR,
        WARN => WARN,
        INFO => INFO,
        _ => TEXT_FAINT,
    };
    div().w(px(6.)).h(px(6.)).rounded_full().bg(rgb(fill))
}
