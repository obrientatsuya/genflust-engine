//! RPG Awesome icon font and curated icon set (contracts/ui-contracts.md 4).
//!
//! Pure module compiled without `gpui`: embeds the TTF with `include_bytes!`,
//! parses the CSS glyph map (TSV) at compile time and exposes the curated
//! `Icon` enum. The GPUI layer only registers `ICON_FONT_BYTES` with
//! `text_system().add_fonts` and asks for `ICON_FONT_FAMILY`.

/// Familia registrada no name table do TTF (nameID 1). O CSS do pack usa o alias
/// `RPGAwesome`, mas o GPUI resolve pelo nome interno do arquivo: `rpg-awesome`.
/// `tests/ui_icons.rs::font_family_matches_the_family_registered_in_the_ttf_name_table`
/// le o name table e falha se este const divergir do TTF.
pub const ICON_FONT_FAMILY: &str = "rpg-awesome";
pub const ICON_FONT_SHA256: &str =
    "0e6bb47167ac866f369332fb505de076e600604509ddd48d911e714635bcde9a";
pub const ICON_FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/rpgawesome-webfont.ttf");

const TSV: &str = include_str!("../assets/fonts/rpg-awesome-map.tsv");
const MAP_LEN: usize = 496;

/// Safe const subslice of the static TSV (no `unsafe`).
const fn tsv_slice(bytes: &'static [u8], start: usize, end: usize) -> &'static str {
    let (_, rest) = bytes.split_at(start);
    let (mid, _) = rest.split_at(end - start);
    match std::str::from_utf8(mid) {
        Ok(name) => name,
        Err(_) => "",
    }
}

const fn parse_tsv() -> [(&'static str, char); MAP_LEN] {
    let bytes = TSV.as_bytes();
    let mut out = [("", '\0'); MAP_LEN];
    let mut i = 0usize;
    let mut entry = 0usize;
    while i < bytes.len() && entry < MAP_LEN {
        let start = i;
        while i < bytes.len() && bytes[i] != b'\t' {
            i += 1;
        }
        let name = tsv_slice(bytes, start, i);
        i += 3; // tab + "U+"
        let mut code = 0u32;
        let mut digits = 0usize;
        while i < bytes.len() && digits < 4 {
            let b = bytes[i];
            let value = if b.is_ascii_digit() {
                (b - b'0') as u32
            } else if b >= b'A' && b <= b'F' {
                (b - b'A') as u32 + 10
            } else {
                break;
            };
            code = code * 16 + value;
            i += 1;
            digits += 1;
        }
        while i < bytes.len() && bytes[i] != b'\n' {
            i += 1;
        }
        i += 1;
        out[entry] = (
            name,
            match char::from_u32(code) {
                Some(ch) => ch,
                None => '\0',
            },
        );
        entry += 1;
    }
    out
}

const MAP: [(&str, char); MAP_LEN] = parse_tsv();

/// The CSS glyph map as `name -> glyph` pairs (496 entries, CSS order).
pub fn icon_map() -> &'static [(&'static str, char)] {
    &MAP
}

/// Glyph lookup by TSV name.
pub fn glyph_for(name: &str) -> Option<char> {
    icon_map()
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, glyph)| *glyph)
}

/// Curated medieval icon subset used by the shell and the four surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    RuneStone,
    Anvil,
    Sword,
    QuillInk,
    Shield,
    ScrollUnfurled,
    Book,
    Cog,
    Save,
    Hourglass,
    Key,
    Torch,
    CrossedSwords,
    Tower,
    Gem,
    LanternFlame,
    Compass,
    Skull,
    RingingBell,
    Clockwork,
    LockedFortress,
    MetalGate,
}

impl Icon {
    pub const ALL: &'static [Icon] = &[
        Icon::RuneStone,
        Icon::Anvil,
        Icon::Sword,
        Icon::QuillInk,
        Icon::Shield,
        Icon::ScrollUnfurled,
        Icon::Book,
        Icon::Cog,
        Icon::Save,
        Icon::Hourglass,
        Icon::Key,
        Icon::Torch,
        Icon::CrossedSwords,
        Icon::Tower,
        Icon::Gem,
        Icon::LanternFlame,
        Icon::Compass,
        Icon::Skull,
        Icon::RingingBell,
        Icon::Clockwork,
        Icon::LockedFortress,
        Icon::MetalGate,
    ];

    /// TSV name of the icon (the `.ra-<name>` class).
    pub fn name(self) -> &'static str {
        match self {
            Icon::RuneStone => "rune-stone",
            Icon::Anvil => "anvil",
            Icon::Sword => "sword",
            Icon::QuillInk => "quill-ink",
            Icon::Shield => "shield",
            Icon::ScrollUnfurled => "scroll-unfurled",
            Icon::Book => "book",
            Icon::Cog => "cog",
            Icon::Save => "save",
            Icon::Hourglass => "hourglass",
            Icon::Key => "key",
            Icon::Torch => "torch",
            Icon::CrossedSwords => "crossed-swords",
            Icon::Tower => "tower",
            Icon::Gem => "gem",
            Icon::LanternFlame => "lantern-flame",
            Icon::Compass => "compass",
            Icon::Skull => "skull",
            Icon::RingingBell => "ringing-bell",
            Icon::Clockwork => "clockwork",
            Icon::LockedFortress => "locked-fortress",
            Icon::MetalGate => "metal-gate",
        }
    }

    /// Private-use glyph in the rpg-awesome font. `?` is a visible fallback
    /// only; `tests/ui_icons.rs` proves every `Icon` is in the TSV and in the
    /// TTF cmap, so the fallback is unreachable for the curated set.
    pub fn glyph(self) -> char {
        glyph_for(self.name()).unwrap_or('?')
    }
}
