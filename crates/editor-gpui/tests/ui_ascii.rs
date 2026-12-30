//! Contract tests for the SCRIPTORIUM ASCII art register (AC-3).
//! Limits and names come from contracts/ui-contracts.md section 5.

use editor_gpui::design_ascii::{
    BRAND_CARTOUCHE, EMPTY_LIVE, EMPTY_SCENE, EMPTY_SPRITE, EMPTY_VFX, KEY_BRACKET_L,
    KEY_BRACKET_R, RULE_HEAVY, RULE_LIGHT, STAGE_CORNER, WORDMARK,
};

#[test]
fn brand_cartouche_fits_one_line_of_64_columns() {
    check_art("BRAND_CARTOUCHE", BRAND_CARTOUCHE, 64, 1);
}

#[test]
fn wordmark_fits_64_by_10() {
    check_art("WORDMARK", WORDMARK, 64, 10);
}

#[test]
fn rules_fit_one_line_of_80_columns() {
    check_art("RULE_LIGHT", RULE_LIGHT, 80, 1);
    check_art("RULE_HEAVY", RULE_HEAVY, 80, 1);
}

#[test]
fn empty_states_fit_48_by_8() {
    check_art("EMPTY_LIVE", EMPTY_LIVE, 48, 8);
    check_art("EMPTY_SPRITE", EMPTY_SPRITE, 48, 8);
    check_art("EMPTY_VFX", EMPTY_VFX, 48, 8);
    check_art("EMPTY_SCENE", EMPTY_SCENE, 48, 8);
}

#[test]
fn stage_corner_and_key_brackets_are_small_ascii_tokens() {
    let corner = STAGE_CORNER.trim_end_matches('\n');
    assert!(!corner.is_empty(), "STAGE_CORNER is empty");
    assert_eq!(corner.lines().count(), 1, "STAGE_CORNER must be 1 line");
    assert!(
        (1..=3).contains(&corner.chars().count()),
        "STAGE_CORNER width {} outside 1..=3",
        corner.chars().count()
    );
    check_ascii_bytes("STAGE_CORNER", STAGE_CORNER);
    for (name, value) in [
        ("KEY_BRACKET_L", KEY_BRACKET_L),
        ("KEY_BRACKET_R", KEY_BRACKET_R),
    ] {
        assert_eq!(value.chars().count(), 1, "{name} must be 1 column");
        check_ascii_bytes(name, value);
    }
    assert_ne!(KEY_BRACKET_L, KEY_BRACKET_R);
}

#[test]
fn ascii_art_is_used_in_the_screens() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut all = String::new();
    collect_rs(&src, &mut all);
    for name in [
        "BRAND_CARTOUCHE",
        "WORDMARK",
        "RULE_LIGHT",
        "RULE_HEAVY",
        "EMPTY_LIVE",
        "EMPTY_SPRITE",
        "EMPTY_VFX",
        "EMPTY_SCENE",
        "STAGE_CORNER",
        "KEY_BRACKET_L",
        "KEY_BRACKET_R",
    ] {
        let usage = format!("design_ascii::{name}");
        assert!(
            all.contains(&usage),
            "{usage} is never referenced in the screens"
        );
    }
}

fn check_art(name: &str, art: &str, max_width: usize, max_height: usize) {
    assert!(!art.is_empty(), "{name} is empty");
    check_ascii_bytes(name, art);
    let lines: Vec<&str> = art.lines().collect();
    assert!(
        lines.len() <= max_height,
        "{name} has {} lines > {max_height}",
        lines.len()
    );
    for (index, line) in lines.iter().enumerate() {
        let width = line.chars().count();
        assert!(
            width <= max_width,
            "{name} line {index} width {width} > {max_width}: {line:?}"
        );
        assert!(
            !line.ends_with(' '),
            "{name} line {index} has trailing space: {line:?}"
        );
    }
}

fn check_ascii_bytes(name: &str, art: &str) {
    for ch in art.chars() {
        assert!(
            (0x20..=0x7E).contains(&(ch as u32)) || ch == '\n',
            "{name} contains non 7-bit printable byte U+{:04X}",
            ch as u32
        );
    }
}

fn collect_rs(dir: &std::path::Path, out: &mut String) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            if path.file_name().and_then(|n| n.to_str()) == Some("design_ascii.rs") {
                continue;
            }
            out.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
            out.push('\n');
        }
    }
}
