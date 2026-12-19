//! Exposure-sheet widgets: sheet labels, semantic stamps, metric cells,
//! hairline rows and meters shared by every editor and Live View.
use gpui::{Div, FontWeight, ParentElement, Styled, div, px, relative, rgb};

use super::design::{
    ACCENT, BORDER, ELEVATED, ERR, ERR_BG, INFO, INFO_BG, INK_FAINT, OK, OK_BG, PANEL, TEXT,
    TEXT_FAINT, TEXT_MUTED, WARN, WARN_BG, font_display, font_mono,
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

/// Semantic stamp: tinted sheet cell with matching ink and hairline border.
/// Never colour alone: the label always states the state in words.
pub fn tag(label: impl Into<String>, tone: Tone) -> Div {
    let (bg, fg) = tone_colors(tone);
    div()
        .px_1()
        .py(px(1.))
        .rounded(px(3.))
        .bg(rgb(bg))
        .border_1()
        .border_color(rgb(fg))
        .text_xs()
        .font_family(font_mono())
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(fg))
        .child(label.into())
}

/// Compatibility badge: maps semantic foreground colours to stamps.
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
            .rounded(px(3.))
            .bg(rgb(bg))
            .border_1()
            .border_color(rgb(BORDER))
            .text_xs()
            .font_family(font_mono())
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(if color == TEXT || color == ACCENT {
                TEXT
            } else {
                fg
            }))
            .child(label.into());
    }
    tag(label, tone)
}

/// Exposure-sheet section label: orange registration square, DIN caps title
/// and optional monospaced meta.
pub fn section_header(title: impl Into<String>, meta: Option<String>) -> Div {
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
                .child(div().w(px(5.)).h(px(5.)).bg(rgb(ACCENT)))
                .child(
                    div()
                        .text_xs()
                        .font_family(font_display())
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(TEXT_MUTED))
                        .child(title.into().to_uppercase()),
                ),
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

/// Flat white film cell: 1px cool hairline, 6px radius, no shadow/gradient.
pub fn panel_card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded(px(6.))
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
}

/// One white strip of metric cells separated by hairlines (exposure header).
pub fn metric_strip() -> Div {
    div()
        .flex()
        .flex_row()
        .w_full()
        .min_w(px(0.))
        .flex_shrink_0()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .rounded(px(4.))
        .overflow_hidden()
}

/// A single cell inside `metric_strip`: mono label, display value, mono suffix.
pub fn metric_cell(
    label: impl Into<String>,
    value: impl Into<String>,
    suffix: &str,
    color: u32,
) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.))
        .gap(px(2.))
        .px_3()
        .py_2()
        .border_r_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_xs()
                .font_family(font_mono())
                .text_color(rgb(TEXT_FAINT))
                .child(label.into().to_uppercase()),
        )
        .child(metric_value(value, suffix.to_string(), color))
}

fn metric_value(value: impl Into<String>, suffix: String, color: u32) -> Div {
    let suffix_color = match color {
        OK => OK,
        ERR => ERR,
        WARN => WARN,
        INFO => INFO,
        _ => TEXT_MUTED,
    };
    let mut row = div()
        .flex()
        .flex_row()
        .items_baseline()
        .gap_1()
        .min_w(px(0.))
        .child(
            div()
                .text_lg()
                .font_family(font_display())
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(if color == TEXT { TEXT } else { color }))
                .truncate()
                .child(value.into()),
        );
    if !suffix.is_empty() {
        row = row.child(
            div()
                .text_xs()
                .font_family(font_mono())
                .text_color(rgb(suffix_color))
                .flex_shrink_0()
                .child(suffix),
        );
    }
    row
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
        .py(px(4.))
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .flex_shrink_0()
                .child(label.into()),
        )
        .child(
            div()
                .text_xs()
                .font_family(font_mono())
                .text_color(rgb(value_color))
                .min_w(px(0.))
                .truncate()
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
        .h(px(3.))
        .w_full()
        .bg(rgb(ELEVATED))
        .child(div().h(px(3.)).w(relative(pct)).bg(rgb(fill)))
}

pub fn divider() -> Div {
    div().h(px(1.)).w_full().bg(rgb(BORDER))
}

/// Small square registration lamp; always paired with a text label.
pub fn status_dot(color: u32) -> Div {
    let fill = match color {
        OK => OK,
        ERR => ERR,
        WARN => WARN,
        INFO => INFO,
        INK_FAINT => INK_FAINT,
        _ => TEXT_FAINT,
    };
    div()
        .w(px(7.))
        .h(px(7.))
        .rounded(px(1.))
        .flex_shrink_0()
        .bg(rgb(fill))
}
