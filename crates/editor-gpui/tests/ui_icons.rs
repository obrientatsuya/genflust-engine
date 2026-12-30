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
    // A familia tem que ser a registrada no name table do TTF (nameID 1), senao o GPUI
    // cai no fallback e os glifos PUA nao aparecem. O CSS do pack usa o alias 'RPGAwesome',
    // mas o TTF se chama 'rpg-awesome'.
    assert_eq!(ICON_FONT_FAMILY, "rpg-awesome");
    assert_eq!(ICON_FONT_SHA256, EXPECTED_SHA256);
}

fn ttf_family_name(bytes: &[u8]) -> String {
    let num_tables = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
    let mut name_off = 0usize;
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        if &bytes[rec..rec + 4] == b"name" {
            name_off = u32::from_be_bytes([
                bytes[rec + 8],
                bytes[rec + 9],
                bytes[rec + 10],
                bytes[rec + 11],
            ]) as usize;
        }
    }
    assert!(name_off > 0, "TTF sem tabela name");
    let count = u16::from_be_bytes([bytes[name_off + 2], bytes[name_off + 3]]) as usize;
    let str_off =
        name_off + u16::from_be_bytes([bytes[name_off + 4], bytes[name_off + 5]]) as usize;
    let mut fallback = None;
    for i in 0..count {
        let r = name_off + 6 + i * 12;
        let pid = u16::from_be_bytes([bytes[r], bytes[r + 1]]);
        let nid = u16::from_be_bytes([bytes[r + 6], bytes[r + 7]]);
        let len = u16::from_be_bytes([bytes[r + 8], bytes[r + 9]]) as usize;
        let off = u16::from_be_bytes([bytes[r + 10], bytes[r + 11]]) as usize;
        if nid != 1 {
            continue;
        }
        let s = &bytes[str_off + off..str_off + off + len];
        let text = if pid == 3 || pid == 0 {
            let units: Vec<u16> = s
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes(*c))
                .collect();
            String::from_utf16_lossy(&units)
        } else {
            s.iter().map(|&b| b as char).collect()
        };
        if pid == 3 {
            return text;
        }
        fallback = Some(text);
    }
    fallback.expect("nameID 1 (family) no TTF")
}

#[test]
fn font_family_matches_the_family_registered_in_the_ttf_name_table() {
    let family = ttf_family_name(ICON_FONT_BYTES);
    assert_eq!(
        ICON_FONT_FAMILY, family,
        "ICON_FONT_FAMILY tem que ser a familia real do TTF (nameID 1); request com familia errada cai no fallback e os glifos PUA nao aparecem"
    );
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
fn every_mapped_glyph_exists_in_the_ttf_cmap() {
    let cmap = ttf_cmap(ICON_FONT_BYTES);
    let pua: Vec<u32> = cmap
        .iter()
        .copied()
        .filter(|cp| (0xE900..=0xEAEE).contains(cp))
        .collect();
    assert!(
        pua.len() >= 494,
        "TTF cmap has only {} PUA codepoints",
        pua.len()
    );
    let mut glyphs: Vec<u32> = icon_map().iter().map(|(_, c)| *c as u32).collect();
    glyphs.sort_unstable();
    glyphs.dedup();
    for glyph in glyphs {
        assert!(
            cmap.contains(&glyph),
            "glyph U+{glyph:04X} is not in the TTF cmap"
        );
    }
    for icon in Icon::ALL {
        let cp = icon.glyph() as u32;
        assert_ne!(cp, 0, "Icon::{icon:?} has no glyph");
        assert!(
            cmap.contains(&cp),
            "Icon::{icon:?} U+{cp:04X} missing from TTF cmap"
        );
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

/// Minimal TrueType cmap reader: collects mapped Unicode codepoints from
/// format 4 and format 12 subtables (enough to verify the pack).
fn ttf_cmap(bytes: &[u8]) -> Vec<u32> {
    let u16_at = |off: usize| -> u16 { u16::from_be_bytes([bytes[off], bytes[off + 1]]) };
    let u32_at = |off: usize| -> u32 {
        u32::from_be_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
    };
    let tables = u16_at(4) as usize;
    let mut cmap = None;
    for index in 0..tables {
        let rec = 12 + index * 16;
        if &bytes[rec..rec + 4] == b"cmap" {
            cmap = Some(u32_at(rec + 8) as usize);
        }
    }
    let cmap = cmap.expect("cmap table");
    let records = u16_at(cmap + 2) as usize;
    let mut out = Vec::new();
    for index in 0..records {
        let rec = cmap + 4 + index * 8;
        let sub = cmap + u32_at(rec + 4) as usize;
        match u16_at(sub) {
            4 => {
                let seg_count = u16_at(sub + 6) as usize / 2;
                let end_codes = sub + 14;
                let start_codes = end_codes + seg_count * 2 + 2;
                let deltas = start_codes + seg_count * 2;
                let ranges = deltas + seg_count * 2;
                for seg in 0..seg_count {
                    let end = u16_at(end_codes + seg * 2) as u32;
                    let start = u16_at(start_codes + seg * 2) as u32;
                    let delta = u16_at(deltas + seg * 2) as i16 as i32;
                    let range = u16_at(ranges + seg * 2) as usize;
                    for code in start..=end.min(0xFFFE) {
                        let glyph = if range == 0 {
                            (code as i32 + delta) & 0xFFFF
                        } else {
                            let addr = ranges + seg * 2 + range + 2 * (code - start) as usize;
                            if addr + 2 <= bytes.len() {
                                let g = u16_at(addr) as i32;
                                if g == 0 { 0 } else { (g + delta) & 0xFFFF }
                            } else {
                                0
                            }
                        };
                        if glyph != 0 {
                            out.push(code);
                        }
                    }
                }
            }
            12 => {
                let groups = u32_at(sub + 12) as usize;
                for group in 0..groups {
                    let rec = sub + 16 + group * 12;
                    let start = u32_at(rec);
                    let end = u32_at(rec + 4);
                    let first_glyph = u32_at(rec + 8);
                    for code in start..=end {
                        if first_glyph + (code - start) != 0 {
                            out.push(code);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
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
