//! SCRIPTORIUM widgets: ASCII-ruled section headers, glyph-stamped tags,
//! panel cards and rules. Every state carries a glyph; colour is only a hint
//! (contract section 6). Cells (metrics, fields, meters, lamps) live in
//! `design_cells.rs`.
use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgb};

use crate::design_copy::{STAMP_CHANGE, STAMP_ERROR, STAMP_INFO, STAMP_OK, STAMP_WARN};
use crate::design_icons::Icon;

use super::design::{
    BORDER, CHANGE, CHANGE_BG, ELEVATED, ERR, ERR_BG, INFO, INFO_BG, OK, OK_BG, PANEL, TEXT_FAINT,
    TEXT_MUTED, WARN, WARN_BG, font_display, font_mono, icon_glyph,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Ok,
    Err,
    Warn,
    Info,
    Change,
}

pub fn tone_colors(tone: Tone) -> (u32, u32) {
    match tone {
        Tone::Neutral => (ELEVATED, TEXT_MUTED),
        Tone::Ok => (OK_BG, OK),
        Tone::Err => (ERR_BG, ERR),
        Tone::Warn => (WARN_BG, WARN),
        Tone::Info => (INFO_BG, INFO),
        Tone::Change => (CHANGE_BG, CHANGE),
    }
}

/// Glyph that encodes the tone (state is never colour alone).
pub fn tone_glyph(tone: Tone) -> &'static str {
    match tone {
        Tone::Neutral => "",
        Tone::Ok => STAMP_OK,
        Tone::Err => STAMP_ERROR,
        Tone::Warn => STAMP_WARN,
        Tone::Info => STAMP_INFO,
        Tone::Change => STAMP_CHANGE,
    }
}

fn stamp_prefix(glyph: &str, label: String) -> String {
    if glyph.is_empty() {
        label
    } else {
        format!("{glyph} {label}")
    }
}

/// Semantic stamp: glyph + word on the tinted cell with a 1px ink border.
pub fn tag(label: impl Into<String>, tone: Tone) -> Div {
    let (bg, fg) = tone_colors(tone);
    let text = stamp_prefix(tone_glyph(tone), label.into());
    div()
        .px_1()
        .py(px(1.))
        .bg(rgb(bg))
        .border_1()
        .border_color(rgb(fg))
        .text_xs()
        .font_family(font_mono())
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(fg))
        .whitespace_nowrap()
        .child(text)
}

/// Compatibility badge: alias of `tag` on the same glyph/tint stamps.
pub fn badge(label: impl Into<String>, tone: Tone) -> Div {
    tag(label, tone)
}

/// Icon for a section title (keeps the existing call sites and titles).
fn section_icon(title: &str) -> Icon {
    let title = title.to_ascii_lowercase();
    if title.contains("command") {
        Icon::Cog
    } else if title.contains("timeline") {
        Icon::Hourglass
    } else if title.contains("stage") {
        Icon::Tower
    } else if title.contains("agent") || title.contains("message") {
        Icon::RingingBell
    } else if title.contains("diagnostic") {
        Icon::Skull
    } else if title.contains("frame") {
        Icon::Hourglass
    } else if title.contains("palette") || title.contains("colour") {
        Icon::Gem
    } else if title.contains("animation") {
        Icon::Sword
    } else if title.contains("emitter") || title.contains("life") || title.contains("screen") {
        Icon::Torch
    } else if title.contains("effect") || title.contains("preview") {
        Icon::LanternFlame
    } else if title.contains("component") {
        Icon::Shield
    } else if title.contains("sprite") || title.contains("new") || title.contains("import") {
        Icon::QuillInk
    } else if title.contains("pending") || title.contains("file") {
        Icon::ScrollUnfurled
    } else {
        Icon::Book
    }
}

/// Section header: icon + caps title + mono meta over a clipped ASCII rule.
pub fn section_header(title: impl Into<String>, meta: Option<String>) -> Div {
    let title = title.into();
    let icon = section_icon(&title);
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
                .child(icon_glyph(icon, TEXT_MUTED))
                .child(
                    div()
                        .font_family(font_display())
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(TEXT_MUTED))
                        .child(title.to_uppercase()),
                ),
        );
    if let Some(meta) = meta {
        row = row.child(
            div()
                .flex_shrink_0()
                .text_xs()
                .font_family(font_mono())
                .text_color(rgb(TEXT_FAINT))
                .child(meta),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .w_full()
        .child(row)
        .child(rule(crate::design_ascii::RULE_LIGHT, BORDER))
}

fn rule(art: &'static str, color: u32) -> Div {
    div()
        .w_full()
        .overflow_hidden()
        .font_family(font_mono())
        .text_xs()
        .text_color(rgb(color))
        .whitespace_nowrap()
        .child(art)
}

/// Flat vellum panel: 1px hairline, square corners, no shadow or gradient.
pub fn panel_card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
}

/// Light ASCII rule divider.
pub fn divider() -> Div {
    rule(crate::design_ascii::RULE_LIGHT, BORDER)
}

/// Heavy ASCII rule divider for major splits.
pub fn divider_heavy() -> Div {
    rule(crate::design_ascii::RULE_HEAVY, TEXT_FAINT)
}
