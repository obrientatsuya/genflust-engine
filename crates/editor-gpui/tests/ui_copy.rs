//! Contract tests for UI copy and the text-affordance rule (AC-5).
//! Source of truth: contracts/ui-contracts.md section 7.

use std::path::{Path, PathBuf};

use editor_gpui::design_copy::{BANNED_COPY, TEXTS};

/// The exact ban list from the contract (independent copy).
const CONTRACT_BANNED: &[&str] = &[
    "Loop and fps come from the animation metadata.",
    "Uses the Name above; choose a fresh name before importing.",
    "Creates assets/<name>.png + sidecar TOML.",
    "Document matches disk. Edits stay staged until Save.",
    "Ctrl+S saves. New / Import creates a sprite or imports PSD/PNG.",
    "This project runs from main.luau.",
    "Click an entity in the scene or the game.",
    "Select an entity in the outliner or stage.",
    "Select a tick above to inspect the event.",
    "Run a command or edit a file. Actions appear here.",
    "No actions yet. File edits, checks and trace events appear here.",
    "Waiting for the agent",
    "Click/drag stage to select and move",
    "320x180 scene space | click to select, drag to move Transform",
    "Live preview | runtime Juice engine | same seed, same pixels",
    "DRAW -> FRAMES -> PLAY -> SAVE",
    "Drop PSD/PNG to import",
    "1x",
];

#[test]
fn banned_copy_list_matches_the_contract_exactly() {
    assert_eq!(BANNED_COPY, CONTRACT_BANNED);
}

#[test]
fn no_banned_phrase_survives_in_any_source_file() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs(&src, &mut files);
    let mut hits = Vec::new();
    for file in files {
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // The ban list itself lives in design_copy.rs.
        if name == "design_copy.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for (line_no, line) in text.lines().enumerate() {
            for phrase in CONTRACT_BANNED {
                if contains_phrase(line, phrase) {
                    hits.push(format!("{}:{}: {phrase:?}", file.display(), line_no + 1));
                }
            }
        }
    }
    assert!(hits.is_empty(), "banned copy still present: {hits:#?}");
}

#[test]
fn ui_texts_are_centralised_and_obey_the_copy_limits() {
    assert!(
        TEXTS.len() >= 12,
        "design_copy::TEXTS must list the UI copy, got {} entries",
        TEXTS.len()
    );
    let mut seen = Vec::new();
    for text in TEXTS {
        assert!(!text.is_empty(), "empty UI text");
        assert!(
            text.chars().count() <= 28,
            "UI text too long ({} chars): {text:?}",
            text.chars().count()
        );
        assert!(!text.ends_with('.'), "UI text ends with a period: {text:?}");
        assert!(text.is_ascii(), "UI text is not ASCII: {text:?}");
        let lower = text.to_ascii_lowercase();
        for banned in ["click", "press", "you", "your"] {
            assert!(
                !lower.contains(banned),
                "UI text contains {banned:?}: {text:?}"
            );
        }
        assert!(!seen.contains(text), "duplicate UI text: {text:?}");
        seen.push(*text);
    }
}

#[test]
fn contract_stamp_glyphs_are_in_texts_and_within_limits() {
    const CONTRACT_STAMPS: &[&str] = &["[+]", "[x]", "[!]", "[i]", "[~]", "[*]", "[>]", "[||]"];
    for glyph in CONTRACT_STAMPS {
        assert!(glyph.is_ascii(), "stamp not ASCII: {glyph:?}");
        assert!(glyph.chars().count() <= 28);
        assert!(!glyph.ends_with('.'));
        assert!(
            TEXTS.contains(glyph),
            "contract stamp {glyph:?} missing from design_copy::TEXTS"
        );
    }
}

#[test]
fn banned_phrases_are_detected_by_the_scanner() {
    assert!(contains_phrase("hint(\"1x\")", "1x"));
    assert!(contains_phrase(
        "x.child(\"Drop PSD/PNG to import\")",
        "Drop PSD/PNG to import"
    ));
    assert!(!contains_phrase("use editor_core::preview_1x;", "1x"));
    assert!(!contains_phrase("preview_1x(doc)", "1x"));
}

#[test]
fn prose_scanner_flags_screen_copy_and_allows_format_skeletons() {
    assert!(literal_has_prose("Play preview"));
    assert!(literal_has_prose("{} in palette"));
    assert!(literal_has_prose("All checks passed"));
    assert!(!literal_has_prose("{old} -> {new}"));
    assert!(literal_has_prose("{}x{} | drag"));
    assert!(!literal_has_prose("{frame_w}x{frame_h} | {}"));
    assert!(!literal_has_prose("feed-row"));
}

#[test]
fn screen_literals_with_prose_must_live_in_design_copy() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs(&src, &mut files);
    let mut offenders = Vec::new();
    for file in files {
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !is_screen_file(name) {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for literal in string_literals(&text) {
            if literal_has_prose(&literal) {
                offenders.push(format!("{name}: {literal:?}"));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "UI prose literals outside design_copy.rs: {offenders:#?}"
    );
}

/// Screen modules under copy audit. Design-system internals, tests and the
/// window/CLI bootstrap errors in `lib.rs`/`window.rs`/`live_open.rs` are
/// outside the screen copy surface (documented in DESIGN.md).
fn is_screen_file(name: &str) -> bool {
    !matches!(
        name,
        "lib.rs" | "tests.rs" | "window.rs" | "live_open.rs" | "live_backend.rs" | "frame_clock.rs"
    ) && !name.starts_with("design_")
        && name != "design.rs"
}

/// Extract plain string literals, skipping line and block comments.
fn string_literals(source: &str) -> Vec<String> {
    let chars: Vec<char> = source.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            let mut depth = 1;
            while i < chars.len() && depth > 0 {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if chars[i] == '"' {
            i += 1;
            let mut literal = String::new();
            while i < chars.len() {
                if chars[i] == '\\' {
                    if let Some(next) = chars.get(i + 1) {
                        literal.push('\\');
                        literal.push(*next);
                    }
                    i += 2;
                } else if chars[i] == '"' {
                    i += 1;
                    break;
                } else {
                    literal.push(chars[i]);
                    i += 1;
                }
            }
            out.push(literal);
        } else {
            i += 1;
        }
    }
    out
}

/// A literal needs to be centralised when, after stripping `{...}` format
/// placeholders, it still carries whitespace and an alphabetic word of two
/// or more letters. IDs, keys and format skeletons pass.
fn literal_has_prose(literal: &str) -> bool {
    let stripped = strip_placeholders(literal);
    if !stripped.chars().any(|c| c.is_ascii_whitespace()) {
        return false;
    }
    stripped
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| word.chars().filter(|c| c.is_ascii_alphabetic()).count() >= 2)
}

fn strip_placeholders(literal: &str) -> String {
    let mut out = String::new();
    let mut in_placeholder = false;
    for ch in literal.chars() {
        match ch {
            '{' => in_placeholder = true,
            '}' => in_placeholder = false,
            _ if !in_placeholder => out.push(ch),
            _ => {}
        }
    }
    out
}

/// Phrase match on token boundaries: identifiers such as `preview_1x` are
/// API names, not the banned UI label.
fn contains_phrase(line: &str, needle: &str) -> bool {
    let boundary = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let mut start = 0;
    while let Some(pos) = line[start..].find(needle) {
        let idx = start + pos;
        let before = line[..idx].chars().next_back();
        let after = line[idx + needle.len()..].chars().next();
        if boundary(before) && boundary(after) {
            return true;
        }
        start = idx + 1;
    }
    false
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
