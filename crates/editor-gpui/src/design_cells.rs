//! SCRIPTORIUM cells: metric strips, hairline field rows, ASCII meters and
//! glyph lamps. Every semantic state emits its glyph on its tinted stamp;
//! colour is only a hint (contract section 6).
use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgb};

use super::design::{BORDER, PANEL, TEXT, TEXT_FAINT, TEXT_MUTED, font_display, font_mono};
use super::design_widgets::{Tone, tone_colors, tone_glyph};

/// Ink + tint pair for a tone, or `None` for the neutral ink on paper.
fn tone_stamp(tone: Tone) -> Option<(u32, u32)> {
    if tone == Tone::Neutral {
        None
    } else {
        let (bg, fg) = tone_colors(tone);
        Some((bg, fg))
    }
}

fn stamped(glyph: &str, label: String) -> String {
    if glyph.is_empty() {
        label
    } else {
        format!("{glyph} {label}")
    }
}

/// One strip of metric cells separated by hairlines.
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
        .overflow_hidden()
}

/// A single metric cell: mono label, display value, mono suffix. Semantic
/// tones stamp the value with its glyph on the tone tint.
pub fn metric_cell(
    label: impl Into<String>,
    value: impl Into<String>,
    suffix: &str,
    tone: Tone,
) -> Div {
    let value = stamped(tone_glyph(tone), value.into());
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
        .child(metric_value(value, suffix.to_string(), tone))
}

fn metric_value(value: String, suffix: String, tone: Tone) -> Div {
    let (value_bg, value_fg) = tone_stamp(tone).unwrap_or((PANEL, TEXT));
    let suffix_color = match tone_stamp(tone) {
        Some((_, fg)) => fg,
        None => TEXT_MUTED,
    };
    let mut row = div()
        .flex()
        .flex_row()
        .items_baseline()
        .gap_1()
        .min_w(px(0.))
        .child(
            div()
                .px_1()
                .bg(rgb(value_bg))
                .text_lg()
                .font_family(font_display())
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(value_fg))
                .truncate()
                .child(value),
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

/// Plain label/value row separated by a hairline; semantic tones stamp the
/// value with its glyph on the tone tint.
pub fn field_row(label: impl Into<String>, value: impl Into<String>, tone: Tone) -> Div {
    let value = stamped(tone_glyph(tone), value.into());
    let (value_bg, value_fg) = tone_stamp(tone).unwrap_or((PANEL, TEXT_MUTED));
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
                .font_family(font_mono())
                .text_color(rgb(TEXT_MUTED))
                .flex_shrink_0()
                .child(label.into()),
        )
        .child(
            div()
                .px_1()
                .bg(rgb(value_bg))
                .text_xs()
                .font_family(font_mono())
                .text_color(rgb(value_fg))
                .min_w(px(0.))
                .truncate()
                .child(value),
        )
}

/// ASCII meter `[####------]`: the fill count encodes the ratio and semantic
/// tones add their state glyph in front (never colour alone).
pub fn meter(ratio: f32, tone: Tone) -> Div {
    const SLOTS: usize = 10;
    let clamped = ratio.clamp(0.0, 1.0);
    let filled = ((clamped * SLOTS as f32).round() as usize).min(SLOTS);
    let mut bar = String::new();
    bar.push('[');
    for index in 0..SLOTS {
        bar.push(if index < filled { '#' } else { '-' });
    }
    bar.push(']');
    let text = stamped(tone_glyph(tone), bar);
    let (bg, fg) = tone_stamp(tone).unwrap_or((PANEL, TEXT));
    div()
        .w_full()
        .px_1()
        .bg(rgb(bg))
        .font_family(font_mono())
        .text_xs()
        .text_color(rgb(fg))
        .child(text)
}

/// ASCII registration lamp: glyph is the lamp, tint repeats the tone.
pub fn status_dot(tone: Tone) -> Div {
    let glyph = match tone {
        Tone::Neutral => "(.)",
        Tone::Ok => "(*)",
        Tone::Err => "(x)",
        Tone::Warn => "(!)",
        Tone::Info => "(i)",
        Tone::Change => "(~)",
    };
    let (bg, fg) = tone_stamp(tone).unwrap_or((PANEL, TEXT_FAINT));
    div()
        .flex_shrink_0()
        .px_1()
        .bg(rgb(bg))
        .font_family(font_mono())
        .text_xs()
        .text_color(rgb(fg))
        .child(glyph)
}
