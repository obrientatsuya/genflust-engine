//! TOML field parser for Live View themes (lenient fallback + warnings).
use crate::theme::{FONTS, Theme};

pub(super) fn parse_theme(table: &toml::Table) -> (Theme, Vec<String>) {
    let mut theme = Theme::default();
    let mut warnings = Vec::new();
    let known = [
        "name",
        "bg",
        "surface",
        "frame",
        "text",
        "muted",
        "accent",
        "ok",
        "error",
        "change",
        "new",
        "font",
        "intensity",
    ];
    for key in table.keys() {
        if !known.contains(&key.as_str()) {
            warnings.push(format!("unknown field ignored: {key}"));
        }
    }
    if let Some(v) = table.get("name").and_then(|v| v.as_str()) {
        theme.name = v.to_string();
    }
    for (key, slot) in [
        ("bg", &mut theme.bg),
        ("surface", &mut theme.surface),
        ("frame", &mut theme.frame),
        ("text", &mut theme.text),
        ("muted", &mut theme.muted),
        ("accent", &mut theme.accent),
        ("ok", &mut theme.ok),
        ("error", &mut theme.error),
        ("change", &mut theme.change),
        ("new", &mut theme.new),
    ] {
        match table.get(key) {
            Some(value) => match value.as_integer() {
                Some(i) if (0..32).contains(&i) => *slot = i as u8,
                Some(i) => warnings.push(format!("{key}={i} outside 0..31; using {}", *slot)),
                None => warnings.push(format!("{key} is not an integer; using {}", *slot)),
            },
            None => warnings.push(format!("missing field: {key}; using {}", *slot)),
        }
    }
    if let Some(v) = table.get("font") {
        match v.as_str() {
            Some(font) if FONTS.contains(&font) => theme.font = font.to_string(),
            Some(font) => warnings.push(format!("invalid font '{font}'; using bitmap_5x7")),
            None => warnings.push("font is not text; using bitmap_5x7".into()),
        }
    }
    if let Some(v) = table.get("intensity") {
        match v.as_integer() {
            Some(i) if (0..=3).contains(&i) => theme.intensity = i as u8,
            Some(i) => warnings.push(format!("intensity={i} outside 0..3; using 2")),
            None => warnings.push("intensity is not an integer; using 2".into()),
        }
    }
    warnings.extend(theme.contrast_warnings());
    (theme, warnings)
}
