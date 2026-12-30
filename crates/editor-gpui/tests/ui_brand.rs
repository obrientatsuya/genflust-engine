//! Contract tests for the owner-provided brand icon (`icone_ascii.ico`) and
//! its wiring into the GPUI windows and the engine.exe resource (AC-4/AC-7).

use editor_gpui::design_brand::{
    BRAND_ICON_BYTES, BRAND_ICON_LEN, BRAND_ICON_SHA256, icon_file_path, is_valid_ico,
};

#[test]
fn brand_ico_is_valid_and_matches_the_contract_file() {
    assert_eq!(BRAND_ICON_BYTES.len(), BRAND_ICON_LEN);
    assert_eq!(BRAND_ICON_LEN, 45_512);
    assert_eq!(BRAND_ICON_SHA256.len(), 64, "sha256 hex length");
    assert!(BRAND_ICON_SHA256.starts_with("2f1dc3c5cdf4a1a0"));
    assert_eq!(
        &BRAND_ICON_BYTES[..4],
        &[0x00, 0x00, 0x01, 0x00],
        "ICO header"
    );
    assert!(
        is_valid_ico(BRAND_ICON_BYTES),
        "ICO directory entries inside file"
    );
    let on_disk =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/brand/icone_ascii.ico");
    let meta = on_disk
        .metadata()
        .expect("assets/brand/icone_ascii.ico exists");
    assert_eq!(meta.len() as usize, BRAND_ICON_LEN);
}

#[test]
fn ico_validator_rejects_broken_headers() {
    assert!(!is_valid_ico(&[]));
    assert!(!is_valid_ico(&[0, 0, 1, 0, 1, 0]));
    assert!(!is_valid_ico(&[1, 0, 1, 0, 1, 0]));
    // one entry that points past the end of the buffer
    let mut bad = vec![0u8, 0, 1, 0, 1, 0];
    bad.extend_from_slice(&[0u8; 16]);
    bad[14..16].copy_from_slice(&[0xff, 0xff]);
    assert!(!is_valid_ico(&bad));
}

#[test]
fn embedded_ico_is_materialised_once_for_win32_load_image() {
    let path = icon_file_path().expect("materialise brand ico");
    assert!(path.exists());
    let bytes = std::fs::read(&path).expect("read materialised ico");
    assert_eq!(bytes, BRAND_ICON_BYTES);
    let again = icon_file_path().expect("idempotent materialise");
    assert_eq!(again, path);
    assert_eq!(std::fs::read(&again).unwrap(), BRAND_ICON_BYTES);
}

fn src(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
}

#[test]
fn every_window_applies_the_brand_icon_and_sets_a_title() {
    // Both GPUI window openers must apply the brand icon and set the native title.
    for file in ["window.rs", "live_open.rs"] {
        let text = src(file);
        assert!(
            text.contains("apply_window_icon"),
            "{file} deve chamar design_brand::apply_window_icon na janela"
        );
        assert!(
            text.contains("titlebar: Some(TitlebarOptions"),
            "{file} deve definir titlebar com titulo (a janela estava sem titulo)"
        );
        assert!(
            text.contains("title: Some("),
            "{file} deve passar title: Some(...)"
        );
    }
    // Titles are per surface.
    let lib = src("lib.rs");
    for title in [
        "\"Genflust: Sprite editor\"",
        "\"Genflust: VFX editor\"",
        "\"Genflust: Scene editor\"",
    ] {
        assert!(
            lib.contains(title),
            "lib.rs deve abrir a superficie com titulo {title}"
        );
    }
    assert!(
        src("live_open.rs").contains("Genflust: Live View"),
        "live_open.rs deve usar o titulo Genflust: Live View"
    );
}

#[test]
fn engine_exe_embeds_the_same_ico_as_a_windows_resource() {
    let app_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .join("app");
    let rc = std::fs::read_to_string(app_dir.join("icon.rc")).expect("crates/app/icon.rc");
    assert!(rc.contains("ICON"), "icon.rc define um ICON");
    assert!(
        rc.contains("icone_ascii.ico"),
        "icon.rc usa o icone do dono"
    );
    let build = std::fs::read_to_string(app_dir.join("build.rs")).expect("crates/app/build.rs");
    assert!(
        build.contains("embed_resource::compile"),
        "build.rs compila o rc"
    );
    assert!(
        build.contains("CARGO_CFG_TARGET_OS"),
        "build.rs so compila rc no Windows"
    );
    let cargo = std::fs::read_to_string(app_dir.join("Cargo.toml")).expect("crates/app/Cargo.toml");
    assert!(
        cargo.contains("embed-resource"),
        "app declara build-dependency embed-resource"
    );
}
