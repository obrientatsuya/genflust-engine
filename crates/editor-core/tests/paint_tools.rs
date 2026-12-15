//! ENG-07-03: lápis contínuo, borracha/transparência, conta-gotas e simetria.
mod common;

use common::{blank_project, open, pixel, project_with, write};
use editor_core::{EditSession, Symmetry, TRANSPARENT, Tool};

#[test]
fn pencil_interpolates_fast_drag_stays_in_bounds_and_undo_is_one_gesture() {
    let (dir, mut s) = open("pencil", 8, 6);
    s.set_color(3).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(0, 0).unwrap();
    s.pointer_move(7, 3).unwrap();
    s.pointer_move(12, 9).unwrap(); // fora do canvas: recortado
    s.pointer_up().unwrap();
    for point in editor_core::line_points(0, 0, 7, 3) {
        assert_eq!(pixel(&s, point.0 as u32, point.1 as u32), 3, "{point:?}");
    }
    assert_eq!(s.history.undo_count(), 1, "um gesto = uma entrada");
    s.undo().unwrap();
    assert!(s.active_pixels().iter().all(|&p| p == TRANSPARENT));
    s.redo().unwrap();
    assert_eq!(pixel(&s, 0, 0), 3);
    assert_eq!(pixel(&s, 7, 3), 3);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn eraser_respects_selection_and_transparency_roundtrips_without_changing_palette() {
    let (dir, mut s) = open("eraser", 6, 6);
    s.set_color(5).unwrap();
    s.tool = Tool::RectFilled;
    s.pointer_down(0, 0).unwrap();
    s.pointer_move(5, 5).unwrap();
    s.pointer_up().unwrap();
    let palette_before = s.doc.palette.clone();
    // Seleciona apenas a coluna 2 e apaga com a borracha.
    s.selection = Some(editor_core::Selection {
        x: 2,
        y: 0,
        w: 1,
        h: 6,
    });
    s.tool = Tool::Eraser;
    s.pointer_down(2, 0).unwrap();
    s.pointer_move(2, 5).unwrap();
    s.pointer_up().unwrap();
    for y in 0..6 {
        assert_eq!(pixel(&s, 1, y), 5, "fora da seleção preservado");
        assert_eq!(pixel(&s, 2, y), TRANSPARENT, "seleção apagada");
        assert_eq!(pixel(&s, 5, y), 5, "fora da seleção preservado");
    }
    s.save().unwrap();
    let reopened = EditSession::open(&dir, "hero").unwrap();
    assert_eq!(reopened.doc.palette, palette_before);
    assert_eq!(reopened.composite_active()[2], TRANSPARENT);
    assert_eq!(reopened.composite_active()[0], 5);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn eyedropper_picks_exact_index_without_creating_palette_entries() {
    let dir = project_with(
        "pick",
        4,
        4,
        &[1, 2, 7, 8, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14, 15, 0],
        "",
    );
    let mut s = EditSession::open(&dir, "hero").unwrap();
    let palette = s.doc.palette.clone();
    s.set_color(2).unwrap();
    s.tool = Tool::Eyedropper;
    s.pointer_down(2, 0).unwrap();
    assert_eq!(s.color, 7, "índice real do pixel amostrado");
    assert_eq!(s.history.undo_count(), 0, "conta-gotas não edita documento");
    let err = s.set_color(32).unwrap_err();
    assert_eq!(err.code, "E153");
    assert_eq!(s.doc.palette, palette);
    assert_eq!(
        s.doc.pixels,
        vec![1, 2, 7, 8, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14, 15, 0]
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn symmetry_mirrors_axis_pixel_once_and_undo_removes_whole_gesture() {
    let (dir, mut s) = open("sym", 7, 7);
    s.set_color(8).unwrap();
    s.tool = Tool::Pencil;
    s.symmetry = Symmetry {
        axis_x: Some(3.0),
        axis_y: Some(3.0),
    };
    // Pixel no centro (3,3) aparece em todos os espelhos expandidos, mas é
    // aplicado uma vez; undo desfaz o gesto inteiro em uma entrada.
    s.pointer_down(3, 3).unwrap();
    s.pointer_move(4, 2).unwrap();
    s.pointer_up().unwrap();
    assert_eq!(pixel(&s, 3, 3), 8);
    assert_eq!(pixel(&s, 4, 2), 8);
    assert_eq!(pixel(&s, 2, 2), 8, "espelho X");
    assert_eq!(pixel(&s, 4, 4), 8, "espelho Y");
    assert_eq!(pixel(&s, 2, 4), 8, "espelho XY");
    assert_eq!(s.history.undo_count(), 1);
    s.undo().unwrap();
    assert!(s.active_pixels().iter().all(|&p| p == TRANSPARENT));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn hidden_project_palette_is_the_same_loaded_by_editor_and_runtime() {
    let dir = blank_project("palette-same", 2, 2);
    write(&dir, "palette.txt", "1 ff0000\n2 00ff00\n");
    write(
        &dir,
        "engine.toml",
        "name = \"ed7\"\npalette = \"palette.txt\"\n",
    );
    let s = EditSession::open(&dir, "hero").unwrap();
    let palette = gfx::Palette::load(&dir.join("palette.txt")).unwrap();
    assert_eq!(s.doc.palette, palette);
    assert_eq!(s.doc.palette.rgba(1).r, 0xff);
    std::fs::remove_dir_all(&dir).ok();
}
