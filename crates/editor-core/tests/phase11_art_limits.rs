//! Phase 11 (ENG-11-08) evidence for art features kept outside v1: supported
//! import formats and their strict limits, bounded closed tool set, and the
//! cost/interoperability boundary. No production support is added.
use std::path::PathBuf;

use editor_core::{Tool, load_import_image};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p11-art-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn psd(width: u32, height: u32, depth: u16, mode: u16, channels: u16, planes: &[u8]) -> Vec<u8> {
    let mut d = Vec::new();
    d.extend_from_slice(b"8BPS");
    d.extend_from_slice(&1u16.to_be_bytes());
    d.extend_from_slice(&[0; 6]);
    d.extend_from_slice(&channels.to_be_bytes());
    d.extend_from_slice(&height.to_be_bytes());
    d.extend_from_slice(&width.to_be_bytes());
    d.extend_from_slice(&depth.to_be_bytes());
    d.extend_from_slice(&mode.to_be_bytes());
    d.extend_from_slice(&0u32.to_be_bytes()); // color mode data
    d.extend_from_slice(&0u32.to_be_bytes()); // image resources
    d.extend_from_slice(&0u32.to_be_bytes()); // layer/mask (none: merged composite only)
    d.extend_from_slice(&0u16.to_be_bytes()); // raw compression
    d.extend_from_slice(planes);
    d
}

#[test]
fn psd_merged_composite_import_is_bounded_and_layered_formats_are_rejected() {
    let dir = scratch("psd");
    // 2x1 RGB merged composite (planar channels).
    let raw = psd(2, 1, 8, 3, 3, &[255, 0, 0, 255, 0, 0]);
    let path = dir.join("merged.psd");
    std::fs::write(&path, raw).unwrap();
    let img = load_import_image(&path).unwrap();
    assert_eq!((img.width, img.height), (2, 1));
    assert_eq!(img.rgba, vec![255, 0, 0, 255, 0, 255, 0, 255]);

    // 16-bit PSD is outside the editor limit (E170 with export fix).
    let deep = psd(1, 1, 16, 3, 3, &[0; 6]);
    let deep_path = dir.join("deep.psd");
    std::fs::write(&deep_path, deep).unwrap();
    let err = load_import_image(&deep_path).unwrap_err();
    assert_eq!(err.code, "E170");
    assert!(err.fix.contains("8-bit"));

    // CMYK mode is unsupported.
    let cmyk = psd(1, 1, 8, 4, 4, &[0; 4]);
    let cmyk_path = dir.join("cmyk.psd");
    std::fs::write(&cmyk_path, cmyk).unwrap();
    assert_eq!(load_import_image(&cmyk_path).unwrap_err().code, "E170");

    // Alternative exchange formats (layered/vector/animation) are not parsed.
    let ora = dir.join("source.ora");
    std::fs::write(&ora, b"PK\x03\x04").unwrap();
    let err = load_import_image(&ora).unwrap_err();
    assert_eq!(err.code, "E170");
    assert!(err.msg.contains(".ora"));
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn tool_set_is_closed_and_has_no_complex_brushes_or_filters() {
    let tools = Tool::all();
    assert_eq!(tools.len(), 11);
    let labels: Vec<&str> = tools.iter().map(|t| t.label()).collect();
    assert_eq!(
        labels,
        vec![
            "Pencil",
            "Eraser",
            "Eyedropper",
            "Line",
            "Rectangle",
            "Rect fill",
            "Ellipse",
            "Ellipse fill",
            "Bucket",
            "Select",
            "Move"
        ],
        "closed v1 tool list: no brush dynamics, streak, blur, dither or filter layers"
    );
    // Every gesture is a pixel-index operation on the bounded palette. The
    // cost of adding filters is separate state (blend modes/adjustment layers)
    // not present in AssetMeta/sidecar, so it cannot be a small UI-only change.
    let meta = include_str!("../../assets/src/meta.rs");
    assert!(meta.contains("pub struct AssetMeta"));
    assert!(!meta.contains("adjustment"));
    assert!(!meta.contains("blend_mode"));
}
