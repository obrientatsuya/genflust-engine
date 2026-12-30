//! Contract tests for the SCRIPTORIUM palette tokens (AC-1, AC-2, AC-6).
//! Independent source of truth: contracts/ui-contracts.md sections 2 and 6.

use std::path::{Path, PathBuf};

use editor_gpui::design_tokens::{
    INSPECTOR_W, REQUIRED_PAIRS, SIDEBAR_W, WINDOW_H, WINDOW_W, contrast_ratio, is_achromatic,
    token_value,
};

/// Every token in the contract table 2: (name, hex, achromatic).
const CONTRACT: &[(&str, u32)] = &[
    ("INK", 0x000000),
    ("INK_DEEP", 0x000000),
    ("INK_RAIL", 0x0D0D0D),
    ("INK_HOVER", 0x1F1F1F),
    ("INK_LINE", 0x2A2A2A),
    ("INK_TEXT", 0xFFFFFF),
    ("INK_MUTED", 0xC4C4C4),
    ("INK_FAINT", 0x9E9E9E),
    ("BG", 0xFFFFFF),
    ("PANEL", 0xFFFFFF),
    ("SURFACE", 0xF2F2F2),
    ("ELEVATED", 0xE6E6E6),
    ("HOVER", 0xEDEDED),
    ("BORDER", 0xBDBDBD),
    ("BORDER_STRONG", 0x4D4D4D),
    ("TEXT", 0x000000),
    ("TEXT_MUTED", 0x3D3D3D),
    ("TEXT_FAINT", 0x595959),
    ("ACCENT", 0x000000),
    ("ACCENT_HOVER", 0x1F1F1F),
    ("ACCENT_TEXT", 0xFFFFFF),
    ("GOLD", 0xFFFFFF),
    ("GOLD_HOVER", 0xE6E6E6),
    ("GOLD_TEXT", 0x000000),
    ("MARKER", 0xFFFFFF),
    ("OK", 0x000000),
    ("OK_BG", 0xE6E6E6),
    ("ERR", 0x000000),
    ("ERR_BG", 0xD6D6D6),
    ("WARN", 0x000000),
    ("WARN_BG", 0xBDBDBD),
    ("INFO", 0xFFFFFF),
    ("INFO_BG", 0x4D4D4D),
    ("CHANGE", 0x000000),
    ("CHANGE_BG", 0xD9D9D9),
];

#[test]
fn every_token_matches_the_contract_hex_and_is_achromatic() {
    for (name, hex) in CONTRACT {
        let actual = token_value(name)
            .unwrap_or_else(|| panic!("token {name} missing from design_tokens::TOKENS"));
        assert_eq!(actual, *hex, "token {name} differs from contract");
        assert!(is_achromatic(*hex), "contract {name} is not R==G==B");
        assert!(
            is_achromatic(actual),
            "token {name} = {actual:#08X} is chromatic"
        );
    }
}

#[test]
fn design_tokens_file_has_only_achromatic_contract_hexes() {
    let source = include_str!("../src/design_tokens.rs");
    let contract_hexes: Vec<u32> = CONTRACT.iter().map(|(_, hex)| *hex).collect();
    let hexes = hex_literals(source);
    assert!(
        !hexes.is_empty(),
        "no hex literal found in design_tokens.rs"
    );
    for (value, raw) in hexes {
        assert!(
            is_achromatic(value),
            "design_tokens.rs hex {raw} is chromatic"
        );
        assert!(
            contract_hexes.contains(&value),
            "design_tokens.rs hex {raw} is not in the contract table"
        );
    }
}

#[test]
fn no_hex_colour_literals_outside_design_tokens() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs(&src, &mut files);
    let mut offenders = Vec::new();
    for file in files {
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == "design_tokens.rs" || name == "design_icons.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for raw in colour_literals(&text) {
            offenders.push(format!("{}: {raw}", file.display()));
        }
    }
    assert!(
        offenders.is_empty(),
        "hex colour literals outside design_tokens.rs: {offenders:#?}"
    );
}

#[test]
fn required_pairs_meet_wcag_contrast() {
    assert!(
        REQUIRED_PAIRS.len() >= 24,
        "required pair table is too small: {}",
        REQUIRED_PAIRS.len()
    );
    for (fg, bg, job, min) in REQUIRED_PAIRS {
        let fg_val = token_value(fg).unwrap_or_else(|| panic!("missing fg token {fg}"));
        let bg_val = token_value(bg).unwrap_or_else(|| panic!("missing bg token {bg}"));
        let ratio = contrast_ratio(fg_val, bg_val);
        assert!(
            ratio >= *min,
            "pair {fg} on {bg} ({job}) = {ratio:.2}:1 < {min}:1"
        );
    }
}

#[test]
fn ink_text_on_ink_reaches_five_point_five() {
    let fg = token_value("INK_TEXT").expect("INK_TEXT");
    let bg = token_value("INK").expect("INK");
    assert!(contrast_ratio(fg, bg) >= 5.5);
}

#[test]
fn state_pairs_are_all_encoded_in_the_contrast_table() {
    for (fg, bg) in [
        ("OK", "OK_BG"),
        ("ERR", "ERR_BG"),
        ("WARN", "WARN_BG"),
        ("INFO", "INFO_BG"),
        ("CHANGE", "CHANGE_BG"),
        ("ACCENT_TEXT", "ACCENT"),
        ("TEXT", "SURFACE"),
        ("BORDER_STRONG", "SURFACE"),
    ] {
        assert!(
            REQUIRED_PAIRS
                .iter()
                .any(|(f, b, _, _)| *f == fg && *b == bg),
            "state pair {fg}/{bg} missing from REQUIRED_PAIRS"
        );
    }
}

#[test]
fn contrast_ratio_matches_known_reference_values() {
    assert!((contrast_ratio(0xFFFFFF, 0x000000) - 21.0).abs() < 0.01);
    assert!((contrast_ratio(0x000000, 0x000000) - 1.0).abs() < 0.001);
    assert!(is_achromatic(0x7A7A7A));
    assert!(!is_achromatic(0x132A46));
}

#[test]
fn scanner_catches_eight_digit_hex_and_numeric_rgb() {
    let source =
        "const A: u32 = 0x132A46FF;\nlet c = rgb(19, 42, 70);\nlet d = rgba(19,42,70,255);";
    let hits = colour_literals(source);
    assert!(
        hits.iter().any(|raw| raw == "0x132A46FF"),
        "8-digit hex literal not detected: {hits:#?}"
    );
    assert!(
        hits.iter().any(|raw| raw.starts_with("rgb(19")),
        "numeric rgb(...) literal not detected: {hits:#?}"
    );
    assert!(
        hits.iter().any(|raw| raw.starts_with("rgba(19")),
        "numeric rgba(...) literal not detected: {hits:#?}"
    );
}

#[test]
fn layout_constants_are_unchanged() {
    assert_eq!(SIDEBAR_W, 212.0);
    assert_eq!(INSPECTOR_W, 286.0);
    assert_eq!(WINDOW_W, 1280.0);
    assert_eq!(WINDOW_H, 760.0);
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

fn hex_literals(source: &str) -> Vec<(u32, String)> {
    colour_literals(source)
        .into_iter()
        .filter_map(|raw| {
            let digits = raw.strip_prefix("0x")?;
            if digits.len() == 8 {
                return u32::from_str_radix(&digits[..6], 16)
                    .ok()
                    .map(|value| (value, raw));
            }
            u32::from_str_radix(digits, 16)
                .ok()
                .map(|value| (value, raw))
        })
        .collect()
}

/// Colour literals that must not appear outside `design_tokens.rs`: 6- or
/// 8-digit hex and numeric `rgb(...)`/`rgba(...)` calls.
fn colour_literals(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let is_word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    let mut i = 0;
    'outer: while i < bytes.len() {
        if bytes[i] == b'0' && i + 1 < bytes.len() && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X')
        {
            let mut end = i + 2;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            let len = end - (i + 2);
            if len == 6 || len == 8 {
                let before_word = i > 0 && is_word(bytes[i - 1]);
                let after_word = end < bytes.len() && is_word(bytes[end]);
                if !before_word && !after_word {
                    out.push(source[i..end].to_string());
                    i = end;
                    continue;
                }
            }
        }
        for prefix in ["rgba(", "rgb("] {
            let prefix = prefix.as_bytes();
            if i + prefix.len() <= bytes.len() && &bytes[i..i + prefix.len()] == prefix {
                let before_word = i > 0 && is_word(bytes[i - 1]);
                let mut j = i + prefix.len();
                while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
                    j += 1;
                }
                if !before_word && j < bytes.len() && bytes[j].is_ascii_digit() {
                    let limit = (j + 48).min(bytes.len());
                    if let Some(offset) = bytes[j..limit].iter().position(|b| *b == b')') {
                        let end = j + offset + 1;
                        out.push(String::from_utf8_lossy(&bytes[i..end]).into_owned());
                        i = end;
                        continue 'outer;
                    }
                }
            }
        }
        i += 1;
    }
    out
}
