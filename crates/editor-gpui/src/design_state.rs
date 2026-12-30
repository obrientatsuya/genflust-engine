//! SCRIPTORIUM state encoding (contracts/ui-contracts.md section 6): every
//! state maps to a glyph plus a fg/bg pair, never colour alone. Pure module
//! compiled without `gpui` so the state tests run on the default build.

use editor_core::FieldOrigin;

use crate::design_copy::{STAMP_CHANGE, STAMP_ERROR, STAMP_INFO, STAMP_OK, STAMP_WARN};
use crate::design_tokens::{
    CHANGE, CHANGE_BG, ELEVATED, ERR, ERR_BG, INFO, INFO_BG, OK, OK_BG, TEXT, TEXT_FAINT,
    TEXT_MUTED, WARN, WARN_BG,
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

impl Tone {
    pub const ALL: &'static [Tone] = &[
        Tone::Neutral,
        Tone::Ok,
        Tone::Err,
        Tone::Warn,
        Tone::Info,
        Tone::Change,
    ];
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

/// Stamp text: glyph then label (`[+] OK`), or the bare label for Neutral.
pub fn stamp(tone: Tone, label: &str) -> String {
    let glyph = tone_glyph(tone);
    if glyph.is_empty() {
        label.to_string()
    } else {
        format!("{glyph} {label}")
    }
}

/// Ink for a field-origin label on `SURFACE` (all pairs >= 4.5:1).
pub fn field_origin_color(origin: FieldOrigin) -> u32 {
    match origin {
        FieldOrigin::Explicit => TEXT,
        FieldOrigin::Preset => TEXT_MUTED,
        FieldOrigin::SchemaDefault => TEXT_FAINT,
    }
}

/// Border ink for a selected curve keyframe cell (>= 3:1 on paper).
pub fn selection_border() -> u32 {
    TEXT
}

/// First line of a diagnostics card: error glyph, code and message.
pub fn diagnostic_head(code: &str, msg: &str) -> String {
    format!("{} {code}: {msg}", STAMP_ERROR)
}

/// Pending-diff row value: change glyph plus `old -> new`.
pub fn pending_row_text(old: &str, new: &str) -> String {
    format!("{} {old} -> {new}", STAMP_CHANGE)
}
