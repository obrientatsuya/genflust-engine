//! SCRIPTORIUM palette tokens (contracts/ui-contracts.md section 2).
//!
//! Single source of truth for the editor colours, the layout constants and
//! the contrast table. Pure module: compiled without the `gpui` feature so the
//! contract tests run on the default build. Every value is achromatic
//! (R == G == B): black shell, white vellum paper, grey hairlines.

// Black shell: programme bars, rails and dark stage mat.
pub const INK: u32 = 0x000000;
pub const INK_DEEP: u32 = 0x000000;
pub const INK_RAIL: u32 = 0x0D0D0D;
pub const INK_HOVER: u32 = 0x1F1F1F;
pub const INK_LINE: u32 = 0x2A2A2A;
pub const INK_TEXT: u32 = 0xFFFFFF;
pub const INK_MUTED: u32 = 0xC4C4C4;
pub const INK_FAINT: u32 = 0x9E9E9E;

// Vellum work ground.
pub const BG: u32 = 0xFFFFFF;
pub const PANEL: u32 = 0xFFFFFF;
pub const SURFACE: u32 = 0xF2F2F2;
pub const ELEVATED: u32 = 0xE6E6E6;
pub const HOVER: u32 = 0xEDEDED;
pub const BORDER: u32 = 0xBDBDBD;
pub const BORDER_STRONG: u32 = 0x4D4D4D;

// Ink on vellum.
pub const TEXT: u32 = 0x000000;
pub const TEXT_MUTED: u32 = 0x3D3D3D;
pub const TEXT_FAINT: u32 = 0x595959;

// Primary action: solid black block on paper.
pub const ACCENT: u32 = 0x000000;
pub const ACCENT_HOVER: u32 = 0x1F1F1F;
pub const ACCENT_TEXT: u32 = 0xFFFFFF;
// Highlight on the black shell: white block with black text.
pub const GOLD: u32 = 0xFFFFFF;
pub const GOLD_HOVER: u32 = 0xE6E6E6;
pub const GOLD_TEXT: u32 = 0x000000;
// Selection brackets and click ring over the dark stage.
pub const MARKER: u32 = 0xFFFFFF;

// State stamps: ink foregrounds over grey tints (glyph carries the meaning).
pub const OK: u32 = 0x000000;
pub const ERR: u32 = 0x000000;
pub const WARN: u32 = 0x000000;
pub const INFO: u32 = 0xFFFFFF;
pub const CHANGE: u32 = 0x000000;
pub const OK_BG: u32 = 0xE6E6E6;
pub const ERR_BG: u32 = 0xD6D6D6;
pub const WARN_BG: u32 = 0xBDBDBD;
pub const INFO_BG: u32 = 0x4D4D4D;
pub const CHANGE_BG: u32 = 0xD9D9D9;

pub const SIDEBAR_W: f32 = 212.0;
pub const INSPECTOR_W: f32 = 286.0;
pub const WINDOW_W: f32 = 1280.0;
pub const WINDOW_H: f32 = 760.0;

/// Contract token table: name -> hex, used by lookups and by tests.
pub const TOKENS: &[(&str, u32)] = &[
    ("INK", INK),
    ("INK_DEEP", INK_DEEP),
    ("INK_RAIL", INK_RAIL),
    ("INK_HOVER", INK_HOVER),
    ("INK_LINE", INK_LINE),
    ("INK_TEXT", INK_TEXT),
    ("INK_MUTED", INK_MUTED),
    ("INK_FAINT", INK_FAINT),
    ("BG", BG),
    ("PANEL", PANEL),
    ("SURFACE", SURFACE),
    ("ELEVATED", ELEVATED),
    ("HOVER", HOVER),
    ("BORDER", BORDER),
    ("BORDER_STRONG", BORDER_STRONG),
    ("TEXT", TEXT),
    ("TEXT_MUTED", TEXT_MUTED),
    ("TEXT_FAINT", TEXT_FAINT),
    ("ACCENT", ACCENT),
    ("ACCENT_HOVER", ACCENT_HOVER),
    ("ACCENT_TEXT", ACCENT_TEXT),
    ("GOLD", GOLD),
    ("GOLD_HOVER", GOLD_HOVER),
    ("GOLD_TEXT", GOLD_TEXT),
    ("MARKER", MARKER),
    ("OK", OK),
    ("OK_BG", OK_BG),
    ("ERR", ERR),
    ("ERR_BG", ERR_BG),
    ("WARN", WARN),
    ("WARN_BG", WARN_BG),
    ("INFO", INFO),
    ("INFO_BG", INFO_BG),
    ("CHANGE", CHANGE),
    ("CHANGE_BG", CHANGE_BG),
];

/// Token value by its contract name.
pub fn token_value(name: &str) -> Option<u32> {
    TOKENS
        .iter()
        .find(|(token, _)| *token == name)
        .map(|(_, value)| *value)
}

/// True when the colour has no hue (R == G == B).
pub fn is_achromatic(color: u32) -> bool {
    let r = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let b = color & 0xFF;
    r == g && g == b
}

fn channel(value: u32) -> f32 {
    let srgb = (value & 0xFF) as f32 / 255.0;
    if srgb <= 0.03928 {
        srgb / 12.92
    } else {
        ((srgb + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(color: u32) -> f32 {
    0.2126 * channel(color >> 16) + 0.7152 * channel(color >> 8) + 0.0722 * channel(color)
}

/// WCAG 2.x contrast ratio between two sRGB colours.
pub fn contrast_ratio(fg: u32, bg: u32) -> f32 {
    let a = relative_luminance(fg);
    let b = relative_luminance(bg);
    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

/// Required text/line pairs: (fg token, bg token, job, minimum ratio).
pub const REQUIRED_PAIRS: &[(&str, &str, &str, f32)] = &[
    ("INK_TEXT", "INK", "primary text on shell", 5.5),
    ("INK_MUTED", "INK", "secondary text on shell", 4.5),
    ("INK_FAINT", "INK", "meta text on shell", 4.5),
    ("INK_MUTED", "INK_RAIL", "secondary text on rail", 4.5),
    ("INK_FAINT", "INK_RAIL", "meta text on rail", 4.5),
    ("INK_FAINT", "INK_HOVER", "meta text on hover", 4.5),
    ("BORDER_STRONG", "BG", "input and canvas outline", 3.0),
    ("TEXT", "BG", "primary ink on work ground", 4.5),
    ("TEXT", "PANEL", "primary ink on panel", 4.5),
    ("TEXT", "SURFACE", "primary ink on input", 4.5),
    ("TEXT_MUTED", "BG", "secondary ink on work ground", 4.5),
    ("TEXT_MUTED", "PANEL", "secondary ink on panel", 4.5),
    ("TEXT_MUTED", "SURFACE", "secondary ink on input", 4.5),
    ("TEXT_FAINT", "BG", "meta ink on work ground", 4.5),
    ("TEXT_FAINT", "PANEL", "meta ink on panel", 4.5),
    ("TEXT_FAINT", "SURFACE", "meta ink on input", 4.5),
    ("ACCENT_TEXT", "ACCENT", "primary action label", 4.5),
    ("ACCENT_TEXT", "ACCENT_HOVER", "primary action hover", 4.5),
    ("GOLD_TEXT", "GOLD", "shell highlight label", 4.5),
    ("GOLD_TEXT", "GOLD_HOVER", "shell highlight hover", 4.5),
    ("MARKER", "INK_DEEP", "stage selection brackets", 3.0),
    ("OK", "OK_BG", "ok stamp", 4.5),
    ("ERR", "ERR_BG", "error stamp", 4.5),
    ("WARN", "WARN_BG", "warn stamp", 4.5),
    ("INFO", "INFO_BG", "info and new stamp", 4.5),
    ("CHANGE", "CHANGE_BG", "change stamp", 4.5),
    ("BORDER_STRONG", "SURFACE", "paused stamp border", 3.0),
];
