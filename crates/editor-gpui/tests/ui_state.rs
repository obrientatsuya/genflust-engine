//! State encoding regression tests (AC-6, QA findings 1-3): state is never
//! colour alone and every state foreground reads on its real surface.

use editor_core::FieldOrigin;
use editor_gpui::design_copy::{STAMP_CHANGE, STAMP_ERROR, STAMP_INFO, STAMP_OK, STAMP_WARN};
use editor_gpui::design_state::{
    Tone, diagnostic_head, field_origin_color, pending_row_text, selection_border, stamp,
    tone_colors, tone_glyph,
};
use editor_gpui::design_tokens::{ELEVATED, SURFACE, contrast_ratio};

#[test]
fn every_tone_pair_meets_aa_contrast() {
    for tone in Tone::ALL {
        let (bg, fg) = tone_colors(*tone);
        let ratio = contrast_ratio(fg, bg);
        assert!(
            ratio >= 4.5,
            "tone {tone:?} fg {fg:#08X} on bg {bg:#08X} = {ratio:.2}:1 < 4.5"
        );
    }
}

#[test]
fn every_contract_state_tone_emits_a_unique_glyph() {
    let expected = [
        (Tone::Ok, STAMP_OK),
        (Tone::Err, STAMP_ERROR),
        (Tone::Warn, STAMP_WARN),
        (Tone::Info, STAMP_INFO),
        (Tone::Change, STAMP_CHANGE),
    ];
    let mut seen = Vec::new();
    for (tone, glyph) in expected {
        assert_eq!(tone_glyph(tone), glyph, "glyph for {tone:?}");
        assert!(!glyph.is_empty());
        assert!(!seen.contains(&glyph), "duplicate glyph {glyph}");
        seen.push(glyph);
        let stamped = stamp(tone, "label");
        assert!(
            stamped.starts_with(glyph),
            "stamp({tone:?}) = {stamped:?} must start with {glyph:?}"
        );
        assert!(stamped.ends_with("label"));
    }
    assert!(tone_glyph(Tone::Neutral).is_empty());
    assert_eq!(stamp(Tone::Neutral, "plain"), "plain");
}

#[test]
fn field_origin_labels_read_on_surface() {
    for origin in [
        FieldOrigin::Explicit,
        FieldOrigin::Preset,
        FieldOrigin::SchemaDefault,
    ] {
        let color = field_origin_color(origin);
        let ratio = contrast_ratio(color, SURFACE);
        assert!(
            ratio >= 4.5,
            "origin {origin:?} ink {color:#08X} on SURFACE = {ratio:.2}:1 < 4.5"
        );
    }
}

#[test]
fn selected_keyframe_border_reads_on_elevated_and_surface() {
    let border = selection_border();
    for (name, bg) in [("ELEVATED", ELEVATED), ("SURFACE", SURFACE)] {
        let ratio = contrast_ratio(border, bg);
        assert!(
            ratio >= 3.0,
            "selection border {border:#08X} on {name} = {ratio:.2}:1 < 3.0"
        );
    }
}

#[test]
fn diagnostic_card_head_carries_error_glyph() {
    let head = diagnostic_head("E160", "bad value");
    assert!(
        head.starts_with(STAMP_ERROR),
        "diagnostic head {head:?} must start with {STAMP_ERROR:?}"
    );
    assert!(head.contains("E160"));
    assert!(head.contains("bad value"));
}

#[test]
fn pending_row_carries_change_glyph() {
    let row = pending_row_text("1", "2");
    assert!(
        row.starts_with(STAMP_CHANGE),
        "pending row {row:?} must start with {STAMP_CHANGE:?}"
    );
    assert!(row.contains("1 -> 2"));
}
