//! Contract tests for the RPG Awesome icon pack and curated set (AC-4).
//! Source of truth: contracts/ui-contracts.md section 4.

use std::path::Path;

use editor_gpui::design_icons::{
    ICON_FONT_BYTES, ICON_FONT_FAMILY, ICON_FONT_SHA256, Icon, glyph_for, icon_map,
};

const EXPECTED_SHA256: &str = "0e6bb47167ac866f369332fb505de076e600604509ddd48d911e714635bcde9a";
const EXPECTED_BYTES: usize = 148_988;

#[test]
fn font_family_and_sha_are_the_contract_values() {
    assert_eq!(ICON_FONT_FAMILY, "RPGAwesome");
    assert_eq!(ICON_FONT_SHA256, EXPECTED_SHA256);
}

#[test]
fn embedded_ttf_has_contract_size_and_true_type_header() {
    assert_eq!(
        ICON_FONT_BYTES.len(),
        EXPECTED_BYTES,
        "rpgawesome-webfont.ttf length"
    );
    assert_eq!(
        &ICON_FONT_BYTES[..4],
        &[0x00, 0x01, 0x00, 0x00],
        "TTF sfnt header"
    );
    let on_disk = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/fonts/rpgawesome-webfont.ttf")
        .metadata()
        .expect("TTF asset exists")
        .len();
    assert_eq!(on_disk as usize, EXPECTED_BYTES);
}

#[test]
fn glyph_map_has_the_496_css_entries_in_the_private_use_range() {
    let map = icon_map();
    assert_eq!(map.len(), 496, "rpg-awesome-map.tsv lines");
    let mut names: Vec<&str> = map.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 496, "duplicate icon names in the TSV");
    for (name, glyph) in map {
        assert!(!name.is_empty(), "empty icon name");
        assert!(name.is_ascii(), "icon name {name:?} is not ASCII");
        assert!(
            ('\u{E900}'..='\u{EAEE}').contains(glyph),
            "{name} glyph U+{:04X} outside U+E900..U+EAEE",
            *glyph as u32
        );
    }
}

#[test]
fn known_contract_codepoints_are_mapped() {
    for (name, code) in [
        ("anvil", 0xE909),
        ("sword", 0xE946),
        ("shield", 0xEA96),
        ("scroll-unfurled", 0xEA8F),
        ("book", 0xE93A),
        ("cog", 0xE970),
        ("save", 0xEA8D),
        ("hourglass", 0xEA09),
        ("key", 0xEA16),
        ("torch", 0xEAD1),
        ("crossed-swords", 0xE97D),
        ("rune-stone", 0xEA89),
        ("tower", 0xEAD2),
        ("gem", 0xE9E0),
        ("quill-ink", 0xEA75),
        ("lantern-flame", 0xEA1C),
        ("compass", 0xE972),
        ("skull", 0xEAA1),
        ("ringing-bell", 0xEA83),
        ("clockwork", 0xE969),
        ("locked-fortress", 0xEA35),
        ("metal-gate", 0xEA3E),
    ] {
        assert_eq!(
            glyph_for(name).map(|c| c as u32),
            Some(code),
            "codepoint for {name}"
        );
    }
}

#[test]
fn curated_icon_set_is_between_12_and_40_and_every_icon_is_in_the_map() {
    let all = Icon::ALL;
    assert!(
        (12..=40).contains(&all.len()),
        "curated Icon count {} outside 12..=40",
        all.len()
    );
    let mut names = Vec::new();
    for icon in all {
        let name = icon.name();
        let mapped = glyph_for(name)
            .unwrap_or_else(|| panic!("Icon::{icon:?} name {name:?} missing from TSV"));
        assert_eq!(icon.glyph(), mapped, "Icon::{icon:?} glyph mismatch");
        assert_ne!(icon.glyph(), '\0');
        assert!(!names.contains(&name), "duplicate Icon name {name}");
        names.push(name);
    }
}

#[test]
fn font_is_registered_before_every_window_opens() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in ["window.rs", "live_open.rs"] {
        let text = std::fs::read_to_string(src.join(file)).expect(file);
        assert!(
            text.contains("ICON_FONT_BYTES"),
            "{file} does not register the icon font bytes"
        );
        let add = text
            .find("add_fonts")
            .unwrap_or_else(|| panic!("{file} never calls add_fonts"));
        let open = text
            .find("open_window")
            .unwrap_or_else(|| panic!("{file} never calls open_window"));
        assert!(add < open, "{file}: add_fonts must run before open_window");
        assert!(
            text.contains("Cow::Borrowed"),
            "{file}: add_fonts must borrow the embedded bytes"
        );
    }
    let mut all = String::new();
    collect_rs(&src, &mut all);
    assert!(
        all.contains("ICON_FONT_FAMILY"),
        "icon family is never consumed by the design system"
    );
}

fn collect_rs(dir: &Path, out: &mut String) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            if path.file_name().and_then(|n| n.to_str()) == Some("design_icons.rs") {
                continue;
            }
            out.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
            out.push('\n');
        }
    }
}
