//! Contrato UI (contracts/ui-contracts.md secao 3): paleta headless de 32
//! indices 100% acromatica (P/B), tema default com contraste AA e builtins
//! resolvendo dentro da mesma paleta.
use std::collections::BTreeSet;

use gfx::Rgba;
use live::{LIVE_PALETTE, LiveView, Theme, render};

/// Tabela da secao 3 do contrato, na ordem dos indices 0..31 (0xRRGGBB).
const CONTRACT: [u32; 32] = [
    0xFFFFFF, 0xFFFFFF, 0xF2F2F2, 0xE6E6E6, 0xBDBDBD, 0x000000, 0x3D3D3D, 0x595959, // 0..7
    0x000000, 0x4D4D4D, 0x000000, 0x000000, 0x3D3D3D, 0x1F1F1F, 0x000000, 0x000000, // 8..15
    0xE6E6E6, 0xF2F2F2, 0xE6E6E6, 0xE6E6E6, 0xD6D6D6, 0xD9D9D9, 0x4D4D4D, 0xC4C4C4, // 16..23
    0xE6E6E6, 0x4D4D4D, 0x000000, 0x4D4D4D, 0x000000, 0x3D3D3D, 0x000000, 0x3D3D3D, // 24..31
];

fn hex(c: Rgba) -> u32 {
    (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b)
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-ui-palette-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn live_palette_has_32_achromatic_entries_matching_the_contract() {
    assert_eq!(LIVE_PALETTE.len(), 32);
    for (idx, (color, expected)) in LIVE_PALETTE.iter().zip(CONTRACT).enumerate() {
        assert_eq!(
            (color.r, color.g, color.b),
            (color.r, color.r, color.r),
            "indice {idx} cromatico (#{:06X}); contrato exige R == G == B",
            hex(*color)
        );
        assert_eq!(color.a, 255, "indice {idx} deve ser opaco");
        assert_eq!(
            hex(*color),
            expected,
            "indice {idx}: esperado #{expected:06X}, obtido #{:06X}",
            hex(*color)
        );
    }
}

#[test]
fn default_theme_has_no_contrast_warnings_and_aa_pairs() {
    let theme = Theme::default();
    assert_eq!(theme.bg, 0, "tema default le sobre o indice 0 (bg)");
    let warnings = theme.contrast_warnings();
    assert!(warnings.is_empty(), "default com warnings: {warnings:?}");
    let pairs = [
        ("text", theme.text),
        ("muted", theme.muted),
        ("accent", theme.accent),
        ("ok", theme.ok),
        ("error", theme.error),
        ("change", theme.change),
        ("new", theme.new),
    ];
    for (role, idx) in pairs {
        let ratio = theme.contrast_ratio(idx);
        assert!(
            ratio >= 4.5,
            "par {role} (indice {idx}) com contraste {ratio:.2}:1 abaixo de 4.5:1"
        );
    }
}

#[test]
fn contrast_warnings_flag_pairs_below_aa() {
    // Indice 7 (#595959) sobre bg 4 (#BDBDBD) = 3.73:1: passa num limiar frouxo
    // (2.0), mas reprova no piso AA de 4.5:1 do contrato.
    let theme = Theme {
        bg: 4,
        text: 7,
        ..Theme::default()
    };
    let ratio = theme.contrast_ratio(7);
    assert!(
        (2.0..4.5).contains(&ratio),
        "preparo do teste: contraste {ratio:.2}:1 fora da faixa (2.0..4.5)"
    );
    let warnings = theme.contrast_warnings();
    assert!(
        warnings.iter().any(|w| w.contains("text")),
        "par text abaixo de 4.5:1 deveria avisar: {warnings:?}"
    );
}

#[test]
fn builtin_themes_resolve_inside_the_achromatic_palette() {
    for name in ["default", "high_contrast", "neon"] {
        let theme = Theme::builtin(name).unwrap_or_else(|e| panic!("tema {name}: {e:?}"));
        assert_eq!(theme.name, name);
        theme
            .validate()
            .unwrap_or_else(|e| panic!("tema {name}: {e:?}"));
        for (key, idx) in theme.colors() {
            let color = LIVE_PALETTE
                .get(idx as usize)
                .unwrap_or_else(|| panic!("{name}.{key}={idx} fora da paleta de 32"));
            assert_eq!(
                (color.r, color.g, color.b),
                (color.r, color.r, color.r),
                "{name}.{key} usa indice {idx} cromatico (#{:06X})",
                hex(*color)
            );
        }
    }
}

#[test]
fn headless_dashboard_png_uses_only_achromatic_palette_colors() {
    let view = LiveView::new(Theme::default(), false);
    let dir = scratch("dashboard");
    let out = dir.join("live.png");
    render::save_dashboard(&view, 640, 360, &out).unwrap();
    let (w, h, rgb) = gfx::read_rgb(&out).unwrap();
    assert_eq!((w, h), (640, 360));
    let allowed: BTreeSet<u32> = LIVE_PALETTE.iter().map(|c| hex(*c)).collect();
    let (pixels, rest) = rgb.as_chunks::<3>();
    assert!(rest.is_empty(), "RGB com sobra de {} bytes", rest.len());
    for px in pixels {
        let value = (u32::from(px[0]) << 16) | (u32::from(px[1]) << 8) | u32::from(px[2]);
        assert!(
            px[0] == px[1] && px[1] == px[2],
            "pixel cromatico #{value:06X} no PNG headless"
        );
        assert!(
            allowed.contains(&value),
            "cor #{value:06X} fora da LIVE_PALETTE"
        );
    }
    std::fs::remove_dir_all(&dir).ok();
}
