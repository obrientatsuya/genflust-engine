//! ENG-07-04: linha, retângulo, elipse e balde com preview/cancel/histórico.
mod common;

use common::{blank_project, open, pixel};
use editor_core::{EditSession, Selection, TRANSPARENT, Tool};

#[test]
fn line_preview_does_not_commit_and_cancel_restores_exact_pixels() {
    let (dir, mut s) = open("line", 8, 8);
    let original = s.active_pixels().to_vec();
    s.set_color(4).unwrap();
    s.tool = Tool::Line;
    s.pointer_down(1, 1).unwrap();
    s.pointer_move(6, 4).unwrap();
    let preview = s.composite_active();
    assert_ne!(preview, original, "preview visível durante o arraste");
    assert_eq!(s.history.undo_count(), 0, "ainda não confirmado");
    // Move de novo: preview é recalculado do zero, não acumula traços.
    s.pointer_move(1, 6).unwrap();
    let preview2 = s.composite_active();
    for p in editor_core::line_points(1, 1, 6, 4) {
        if p == (1, 1) {
            continue; // início compartilhado pelo novo traço
        }
        assert_eq!(
            preview2[(p.1 * 8 + p.0) as usize],
            TRANSPARENT,
            "traço antigo saiu"
        );
    }
    s.cancel_gesture();
    assert_eq!(
        s.active_pixels().to_vec(),
        original,
        "cancelar restaura exatamente"
    );
    assert_eq!(s.history.undo_count(), 0);
    s.pointer_down(1, 1).unwrap();
    s.pointer_move(6, 4).unwrap();
    let preview = s.composite_active();
    s.pointer_up().unwrap();
    assert_eq!(
        s.composite_active(),
        preview,
        "preview e confirmado coincidem"
    );
    assert_eq!(s.history.undo_count(), 1);
    for p in editor_core::line_points(1, 1, 6, 4) {
        assert_eq!(pixel(&s, p.0 as u32, p.1 as u32), 4);
    }
    s.undo().unwrap();
    assert_eq!(s.active_pixels().to_vec(), original);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn rectangle_and_ellipse_handle_reversed_drag_single_pixel_and_fill() {
    let (dir, mut s) = open("shapes", 10, 10);
    s.set_color(6).unwrap();
    // Retângulo contorno com arraste invertido.
    s.tool = Tool::Rect;
    s.pointer_down(7, 6).unwrap();
    s.pointer_move(2, 1).unwrap();
    s.pointer_up().unwrap();
    assert_eq!(pixel(&s, 2, 1), 6);
    assert_eq!(pixel(&s, 7, 6), 6);
    assert_eq!(pixel(&s, 5, 1), 6);
    assert_eq!(pixel(&s, 4, 4), TRANSPARENT, "contorno não preenche");
    // Retângulo 1px preenchido.
    s.tool = Tool::RectFilled;
    s.pointer_down(9, 9).unwrap();
    s.pointer_up().unwrap();
    assert_eq!(pixel(&s, 9, 9), 6);
    // Elipse preenchida com arraste invertido: cabe na caixa e preenche centro.
    s.tool = Tool::EllipseFilled;
    s.pointer_down(8, 8).unwrap();
    s.pointer_move(0, 0).unwrap();
    s.pointer_up().unwrap();
    assert_eq!(pixel(&s, 4, 4), 6);
    assert_eq!(pixel(&s, 0, 0), TRANSPARENT, "canto fora da elipse");
    assert_eq!(pixel(&s, 8, 8), TRANSPARENT, "canto fora da elipse");
    assert_eq!(pixel(&s, 4, 0), 6, "topo da elipse");
    // Elipse contorno 1px.
    let (dir2, mut e) = open("ellipse", 10, 10);
    e.set_color(9).unwrap();
    e.tool = Tool::Ellipse;
    e.pointer_down(5, 5).unwrap();
    e.pointer_up().unwrap();
    assert_eq!(pixel(&e, 5, 5), 9);
    assert_eq!(e.history.undo_count(), 1);
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&dir2).ok();
}

#[test]
fn shapes_respect_selection_clip_and_undo_redo_restore_palette_indices() {
    let (dir, mut s) = open("clip", 8, 8);
    s.selection = Some(Selection {
        x: 2,
        y: 2,
        w: 3,
        h: 3,
    });
    s.set_color(7).unwrap();
    s.tool = Tool::RectFilled;
    s.pointer_down(0, 0).unwrap();
    s.pointer_move(7, 7).unwrap();
    s.pointer_up().unwrap();
    assert_eq!(pixel(&s, 1, 1), TRANSPARENT, "fora da seleção");
    assert_eq!(pixel(&s, 2, 2), 7);
    assert_eq!(pixel(&s, 4, 4), 7);
    assert_eq!(pixel(&s, 5, 5), TRANSPARENT, "fora da seleção");
    let after = s.active_pixels().to_vec();
    s.undo().unwrap();
    assert!(s.active_pixels().iter().all(|&p| p == TRANSPARENT));
    s.redo().unwrap();
    assert_eq!(
        s.active_pixels(),
        after.as_slice(),
        "mesmos índices no redo"
    );
    s.set_color(33).unwrap_err();
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn bucket_fills_connected_region_within_selection_and_handles_large_transparent() {
    let (dir, mut s) = open("bucket", 8, 8);
    s.set_color(1).unwrap();
    s.tool = Tool::Pencil;
    // Desenha uma parede vertical no meio.
    s.pointer_down(4, 0).unwrap();
    s.pointer_move(4, 7).unwrap();
    s.pointer_up().unwrap();
    s.set_color(5).unwrap();
    s.tool = Tool::Bucket;
    s.pointer_down(0, 0).unwrap();
    assert_eq!(pixel(&s, 0, 0), 5);
    assert_eq!(pixel(&s, 3, 7), 5, "lado esquerdo preenchido");
    assert_eq!(pixel(&s, 5, 0), TRANSPARENT, "parede bloqueia região");
    // Seleção limita o balde (direita só até x=6).
    s.selection = Some(Selection {
        x: 5,
        y: 0,
        w: 2,
        h: 8,
    });
    s.set_color(2).unwrap();
    s.pointer_down(5, 0).unwrap();
    assert_eq!(pixel(&s, 5, 0), 2);
    assert_eq!(pixel(&s, 6, 7), 2);
    assert_eq!(pixel(&s, 7, 0), TRANSPARENT);
    assert!(s.history.undo_count() >= 3);
    // Imagem grande toda transparente não trava (pilha explícita, limite).
    let big_dir = blank_project("bucket-big", 256, 256);
    let mut big = EditSession::open(&big_dir, "hero").unwrap();
    big.set_color(9).unwrap();
    big.tool = Tool::Bucket;
    big.pointer_down(0, 0).unwrap();
    assert!(big.active_pixels().iter().all(|&p| p == 9));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&big_dir).ok();
}
