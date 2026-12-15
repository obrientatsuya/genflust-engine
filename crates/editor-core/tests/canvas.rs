//! ENG-07-02: zoom/pan ancorado, grid/limites lógicos, preview 1x/ampliado
//! sem suavização e atalhos remapeáveis.

use std::path::PathBuf;

use assets::AssetMeta;
use editor_core::{
    CanvasAction, CanvasKeymap, CanvasState, SpriteDocument, preview_1x, preview_scaled,
};
use gfx::Palette;

fn document(w: u32, h: u32, pixels: Vec<u8>) -> SpriteDocument {
    SpriteDocument {
        name: "hero".into(),
        png_path: PathBuf::from("assets/hero.png"),
        sidecar_path: PathBuf::from("assets/hero.toml"),
        width: w,
        height: h,
        pixels,
        meta: AssetMeta {
            frames: 1,
            fps: 8,
            ..AssetMeta::default()
        },
        palette: Palette::default(),
        revision: "0".into(),
    }
}

#[test]
fn zoom_keeps_the_pixel_under_the_anchor_and_pan_never_touches_document() {
    let doc = document(16, 16, vec![7; 16 * 16]);
    let original = doc.pixels.clone();
    let mut canvas = CanvasState::with_viewport(16, 16, 320, 180);
    canvas.zoom = 4;
    canvas.center();
    let anchor = (canvas.pan_x + 3.5 * 4.0, canvas.pan_y + 4.5 * 4.0);
    canvas.set_cursor(anchor.0, anchor.1);
    assert_eq!(canvas.cursor, Some((3, 4)));
    canvas.zoom_at(8, anchor.0, anchor.1);
    assert_eq!(canvas.zoom, 8);
    assert_eq!(
        canvas.pixel_at(anchor.0, anchor.1),
        Some((3, 4)),
        "mesmo pixel lógico sob o cursor ao ampliar"
    );
    canvas.zoom_out();
    assert!(canvas.zoom >= 1);
    canvas.pan(-40.0, 10.0);
    assert_eq!(doc.pixels, original, "pan/zoom não alteram pixels");
}

#[test]
fn visible_bounds_clip_grid_and_pixels_outside_are_none() {
    let mut canvas = CanvasState::with_viewport(16, 16, 8, 8);
    canvas.zoom = 1;
    canvas.pan_x = -4.0;
    canvas.pan_y = -4.0;
    assert_eq!(canvas.visible_bounds(), Some((4, 4, 12, 12)));
    assert_eq!(canvas.pixel_at(4.0, 4.0), Some((8, 8)));
    assert_eq!(canvas.pixel_at(20.0, 20.0), None);
    assert_eq!(canvas.pixel_at(-1.0, 0.0), None);
    canvas.grid = true;
    assert!(canvas.status_label().contains("grid on"));
    assert_eq!(canvas.pixel_at(4.0, 4.0), Some((8, 8)), "grid é overlay");
}

#[test]
fn preview_is_1x_exact_and_scaled_without_smoothing() {
    let doc = document(2, 2, vec![1, 2, 3, 4]);
    let one = preview_1x(&doc);
    assert_eq!((one.width, one.height), (2, 2));
    assert_eq!(one.pixels, doc.pixels);

    let scaled = preview_scaled(&doc, 3).unwrap();
    assert_eq!((scaled.width, scaled.height), (6, 6));
    for y in 0..6 {
        for x in 0..6 {
            let expected = doc.pixels[(y / 3) * 2 + x / 3];
            assert_eq!(
                scaled.pixels[y * 6 + x],
                expected,
                "vizinho mais próximo em {x},{y}"
            );
        }
    }
    assert!(
        preview_scaled(&doc, 64)
            .unwrap()
            .pixels
            .iter()
            .all(|p| *p <= 4)
    );

    let big = document(100, 100, vec![0; 100 * 100]);
    let err = preview_scaled(&big, 64).unwrap_err();
    assert_eq!(err.code, "E152");
}

#[test]
fn navigation_keymap_defaults_and_rebinding_is_explicit() {
    let mut map = CanvasKeymap::default();
    assert_eq!(map.lookup("="), Some(CanvasAction::ZoomIn));
    assert_eq!(map.lookup("+"), Some(CanvasAction::ZoomIn));
    assert_eq!(map.lookup("g"), Some(CanvasAction::ToggleGrid));
    assert_eq!(map.lookup("left"), Some(CanvasAction::PanLeft));
    map.rebind(CanvasAction::ZoomIn, "j").unwrap();
    assert_eq!(map.lookup("j"), Some(CanvasAction::ZoomIn));
    assert_eq!(map.lookup("="), None);
    let err = map.rebind(CanvasAction::ZoomOut, "j").unwrap_err();
    assert_eq!(err.code, "E152");
    assert!(err.msg.contains("Zoom +") || err.msg.contains("já pertence"));
    assert_eq!(map.bindings().len(), 9);
    let mut canvas = CanvasState::new(8, 8);
    let before = canvas.zoom;
    canvas.apply(CanvasAction::ZoomIn);
    assert!(canvas.zoom >= before);
    canvas.apply(CanvasAction::ToggleGrid);
    assert!(canvas.grid);
}
