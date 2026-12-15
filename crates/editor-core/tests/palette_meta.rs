//! ENG-07-08/09: paleta, ramps, remapeamento, pivô/hitbox/sockets/slices.
mod common;

use common::{blank_project, open, project_with, write};
use editor_core::{ChangeScope, EditSession, RemapPolicy, TRANSPARENT, Tool, render_palette};
use gfx::{Palette, Rgba};

#[test]
fn palette_entry_change_and_pixel_remap_are_distinct_and_undoable() {
    let dir = blank_project("palette", 4, 1);
    write(&dir, "palette.txt", &render_palette(&Palette::default()));
    write(
        &dir,
        "engine.toml",
        "name = \"ed7\"\npalette = \"palette.txt\"\n",
    );
    let mut s = EditSession::open(&dir, "hero").unwrap();
    s.set_color(2).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(0, 0).unwrap();
    s.pointer_up().unwrap();
    s.set_color(3).unwrap();
    s.pointer_down(1, 0).unwrap();
    s.pointer_up().unwrap();
    let pixels_before = s.active_pixels().to_vec();
    let old_palette = s.doc.palette.clone();
    let scope = s.edit_color(2, Rgba::rgb(0x12, 0x34, 0x56)).unwrap();
    assert_eq!(scope.kind, "palette_entry");
    assert_eq!(scope.colors_changed, 1);
    assert_eq!(scope.pixels_changed, 0);
    assert_eq!(
        s.active_pixels(),
        pixels_before.as_slice(),
        "índices conservados"
    );
    assert_eq!(s.doc.palette.colors[2], Rgba::rgb(0x12, 0x34, 0x56));
    s.undo().unwrap();
    assert_eq!(s.doc.palette, old_palette);
    assert_eq!(s.active_pixels(), pixels_before.as_slice());

    let scope = s.remap_color(2, 3).unwrap();
    assert_eq!(scope.kind, "pixel_remap");
    assert_eq!(scope.pixels_changed, 1);
    assert_eq!(scope.frames_affected, 1);
    assert_eq!(scope.layers_affected, 1);
    assert_eq!(s.doc.palette, old_palette, "definições de cor não mudam");
    assert_eq!(s.active_pixels()[0], 3);
    s.undo().unwrap();
    assert_eq!(s.active_pixels(), pixels_before.as_slice());

    let mut swapped = old_palette.clone();
    swapped.colors[0] = Rgba::rgb(1, 2, 3);
    swapped.colors[1] = Rgba::rgb(4, 5, 6);
    let scope = s.swap_palette(swapped.clone()).unwrap();
    assert_eq!(scope.kind, "palette_swap");
    assert_eq!(scope.colors_changed, 2);
    assert_eq!(scope.pixels_changed, 0);
    assert_eq!(
        s.active_pixels(),
        pixels_before.as_slice(),
        "troca conserva índices"
    );
    assert_eq!(s.doc.palette.colors[1], Rgba::rgb(4, 5, 6));
    s.undo().unwrap();
    assert_eq!(s.doc.palette, old_palette);

    // Persistência da paleta via arquivo configurado no projeto.
    s.edit_color(4, Rgba::rgb(0xaa, 0xbb, 0xcc)).unwrap();
    s.save().unwrap();
    let reloaded = EditSession::open(&dir, "hero").unwrap();
    assert_eq!(reloaded.doc.palette.colors[4], Rgba::rgb(0xaa, 0xbb, 0xcc));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn ramps_are_text_metadata_and_do_not_reorder_palette() {
    let (dir, mut s) = open("ramps", 2, 2);
    let palette = s.doc.palette.clone();
    s.add_ramp("fire", vec![8, 9, 10, 11]).unwrap();
    assert_eq!(s.doc.palette, palette, "ramp não reordena paleta");
    assert_eq!(s.doc.meta.ramps[0].colors, vec![8, 9, 10, 11]);
    assert_eq!(s.add_ramp("fire", vec![1]).unwrap_err().code, "E153");
    assert_eq!(s.add_ramp("bad", vec![99]).unwrap_err().code, "E153");
    s.set_ramp_colors("fire", vec![10, 11]).unwrap();
    s.save().unwrap();
    let reopened = EditSession::open(&dir, "hero").unwrap();
    assert_eq!(reopened.doc.meta.ramps[0].colors, vec![10, 11]);
    assert_eq!(reopened.doc.palette, palette);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn palette_reduction_detects_missing_indices_and_requires_explicit_policy() {
    let dir = project_with("reduce", 2, 1, &[1, 7], "");
    let mut s = EditSession::open(&dir, "hero").unwrap();
    let mut map: [Option<u8>; 32] = std::array::from_fn(|i| Some(i as u8));
    map[7] = None;
    let err = s.remap_indices(map).unwrap_err();
    assert_eq!(err.code, "E158");
    assert!(err.msg.contains("7 (1 px)"), "{}", err.msg);
    assert_eq!(s.active_pixels(), &[1, 7], "falha não altera pixels");
    let scope = s
        .remap_indices_with_policy(map, RemapPolicy::DropMissingToTransparent)
        .unwrap();
    assert_eq!(scope.kind, "palette_remap");
    assert_eq!(scope.dropped, vec![(7, 1)]);
    assert_eq!(scope.pixels_changed, 1);
    assert_eq!(s.active_pixels()[1], TRANSPARENT);
    assert_eq!(s.active_pixels()[0], 1);
    s.undo().unwrap();
    assert_eq!(s.active_pixels(), &[1, 7]);
    let report: ChangeScope = scope;
    assert_eq!(report.dropped.len(), 1);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn pivot_hitboxes_sockets_and_slices_validate_without_touching_pixels() {
    let (dir, mut s) = open("meta", 8, 8);
    let pixels = s.active_pixels().to_vec();
    s.set_pivot(Some([4.0, 4.0])).unwrap();
    s.set_hitbox(Some([1.0, 2.0, 4.0, 5.0])).unwrap();
    assert_eq!(
        s.active_pixels(),
        pixels.as_slice(),
        "metadados não mudam pixels"
    );
    assert_eq!(s.set_pivot(Some([20.0, 0.0])).unwrap_err().code, "E153");
    assert_eq!(
        s.set_hitbox(Some([6.0, 6.0, 4.0, 4.0])).unwrap_err().code,
        "E153"
    );
    assert_eq!(
        s.set_hitbox(Some([0.0, 0.0, 0.0, 2.0])).unwrap_err().code,
        "E153"
    );
    s.add_slice("button", 0, 0, 6, 6, [1, 1, 1, 1]).unwrap();
    assert_eq!(
        s.set_slice_margin("button", [4, 4, 1, 1]).unwrap_err().code,
        "E153"
    );
    assert_eq!(
        s.add_slice("bad", 6, 6, 4, 4, [0, 0, 0, 0])
            .unwrap_err()
            .code,
        "E153"
    );
    s.add_socket("hand", 5.0, 2.0).unwrap();
    assert_eq!(s.add_socket("hand", 1.0, 1.0).unwrap_err().code, "E153");

    // Socket usado por attach no projeto não pode ser removido em silêncio.
    write(
        &dir,
        "controllers/holder.luau",
        "local M = {}\nfunction M.load(self, e) ent.attach(e, e, \"hand\") end\nreturn M\n",
    );
    let err = s.remove_socket("hand").unwrap_err();
    assert_eq!(err.code, "E153");
    assert!(err.msg.contains("controllers/holder.luau:2"), "{}", err.msg);
    s.save().unwrap();
    let reopened = EditSession::open(&dir, "hero").unwrap();
    assert_eq!(reopened.doc.meta.pivot, Some([4.0, 4.0]));
    assert_eq!(reopened.doc.meta.hitbox, Some([1.0, 2.0, 4.0, 5.0]));
    assert_eq!(reopened.doc.meta.slices[0].margin, [1, 1, 1, 1]);
    assert_eq!(reopened.doc.meta.slices[0].w, 6);
    assert_eq!(reopened.doc.meta.sockets[0].name, "hand");
    assert_eq!(
        (
            reopened.doc.meta.sockets[0].x,
            reopened.doc.meta.sockets[0].y
        ),
        (5.0, 2.0)
    );
    std::fs::remove_dir_all(&dir).ok();
}
