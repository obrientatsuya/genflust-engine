//! State encoding regression tests (AC-6, QA findings 1-3, R2-1/R2-2): state
//! is never colour alone, every state foreground reads on its real surface,
//! the contract stamp literals are fixed, and the screens are wired to the
//! state helpers.

use std::path::{Path, PathBuf};

use editor_core::FieldOrigin;
use editor_gpui::design_copy;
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
fn stamps_are_the_exact_contract_literals() {
    assert_eq!(design_copy::STAMP_OK, "[+]");
    assert_eq!(design_copy::STAMP_ERROR, "[x]");
    assert_eq!(design_copy::STAMP_WARN, "[!]");
    assert_eq!(design_copy::STAMP_INFO, "[i]");
    assert_eq!(design_copy::STAMP_CHANGE, "[~]");
    assert_eq!(design_copy::STAMP_NEW, "[*]");
    assert_eq!(design_copy::STAMP_LIVE, "[>]");
    assert_eq!(design_copy::STAMP_PAUSED, "[||]");
}

#[test]
fn every_contract_state_tone_emits_a_unique_glyph() {
    let expected = [
        (Tone::Ok, "[+]"),
        (Tone::Err, "[x]"),
        (Tone::Warn, "[!]"),
        (Tone::Info, "[i]"),
        (Tone::Change, "[~]"),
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
        head.starts_with("[x]"),
        "diagnostic head {head:?} must start with \"[x]\""
    );
    assert!(head.contains("E160"));
    assert!(head.contains("bad value"));
}

#[test]
fn pending_row_carries_change_glyph() {
    let row = pending_row_text("1", "2");
    assert!(
        row.starts_with("[~]"),
        "pending row {row:?} must start with \"[~]\""
    );
    assert!(row.contains("1 -> 2"));
}

#[test]
fn state_helpers_are_wired_into_the_screens() {
    let mut missing = Vec::new();
    for (file, helper) in [
        (
            "scene_inspector_components.rs",
            "design_state::field_origin_color",
        ),
        ("vfx_inspector.rs", "design_state::selection_border"),
        ("vfx_sidebar.rs", "design_state::diagnostic_head"),
        ("scene_pending.rs", "design_state::pending_row_text"),
    ] {
        let source = read_src(file);
        let call = format!("{helper}(");
        if !source.contains(&call) {
            missing.push(format!("{file} must call {helper}(...)"));
        }
    }
    assert!(
        missing.is_empty(),
        "screens not wired to state helpers: {missing:#?}"
    );
}

#[test]
fn no_screen_module_paints_with_design_info() {
    let src = src_dir();
    let mut files = Vec::new();
    collect_rs(&src, &mut files);
    let mut hits = Vec::new();
    for file in files {
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !is_screen_file(name) {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for (index, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if code.contains("design::INFO") {
                hits.push(format!("{name}:{}: {}", index + 1, line.trim()));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "screen modules must use named state helpers, not design::INFO: {hits:#?}"
    );
}

fn src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn read_src(file: &str) -> String {
    let path = src_dir().join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("read {}", path.display()))
}

/// Same screen scope as `tests/ui_copy.rs`: design internals, window/CLI
/// bootstrap and tests are outside the screen wiring audit.
fn is_screen_file(name: &str) -> bool {
    !matches!(
        name,
        "lib.rs" | "tests.rs" | "window.rs" | "live_open.rs" | "live_backend.rs" | "frame_clock.rs"
    ) && !name.starts_with("design_")
        && name != "design.rs"
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}
