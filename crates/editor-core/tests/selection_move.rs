//! ENG-07-05: seleção/máscara, mover com preview/confirmar/cancelar e cópia
//! entre frames.
mod common;

use common::{open, pixel};
use editor_core::{Selection, TRANSPARENT, Tool};

#[test]
fn selection_mask_is_pure_and_survives_tool_switch_until_explicit_clear() {
    let (dir, mut s) = open("select", 8, 8);
    let original = s.active_pixels().to_vec();
    s.tool = Tool::Select;
    s.pointer_down(6, 5).unwrap();
    s.pointer_move(2, 1).unwrap();
    s.pointer_up().unwrap();
    assert_eq!(
        s.selection,
        Some(Selection {
            x: 2,
            y: 1,
            w: 5,
            h: 5
        })
    );
    assert_eq!(
        s.active_pixels().to_vec(),
        original,
        "seleção não altera pixels"
    );
    s.set_tool(Tool::Pencil);
    assert_eq!(
        s.selection,
        Some(Selection {
            x: 2,
            y: 1,
            w: 5,
            h: 5
        })
    );
    s.set_tool(Tool::Move);
    assert_eq!(
        s.selection,
        Some(Selection {
            x: 2,
            y: 1,
            w: 5,
            h: 5
        })
    );
    s.clear_selection();
    assert_eq!(s.selection, None);
    assert_eq!(s.history.undo_count(), 0);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn move_preview_matches_confirmed_and_undo_recovers_original() {
    let (dir, mut s) = open("move", 8, 8);
    s.set_color(3).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(1, 1).unwrap();
    s.pointer_move(3, 1).unwrap();
    s.pointer_up().unwrap();
    let original = s.active_pixels().to_vec();
    s.selection = Some(Selection {
        x: 1,
        y: 1,
        w: 3,
        h: 1,
    });
    s.tool = Tool::Move;
    s.pointer_down(2, 1).unwrap();
    s.pointer_move(4, 4).unwrap();
    let preview = s.composite_active();
    assert_eq!(preview[9], TRANSPARENT, "origem limpa no preview");
    assert_eq!(preview[4 * 8 + 4], 3, "destino no preview");
    s.pointer_up().unwrap();
    assert_eq!(s.composite_active(), preview, "preview == confirmado");
    let after = s.active_pixels().to_vec();
    assert_ne!(after, original);
    assert_eq!(
        s.selection,
        Some(Selection {
            x: 3,
            y: 4,
            w: 3,
            h: 1
        })
    );
    s.undo().unwrap();
    assert_eq!(
        s.active_pixels().to_vec(),
        original,
        "undo recupera original"
    );
    assert_eq!(
        s.selection,
        Some(Selection {
            x: 1,
            y: 1,
            w: 3,
            h: 1
        })
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn move_clamps_at_border_so_no_pixel_is_silently_lost_and_escape_cancels() {
    let (dir, mut s) = open("move-edge", 6, 6);
    s.set_color(7).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(0, 2).unwrap();
    s.pointer_move(2, 2).unwrap();
    s.pointer_up().unwrap();
    let original = s.active_pixels().to_vec();
    s.selection = Some(Selection {
        x: 0,
        y: 2,
        w: 3,
        h: 1,
    });
    s.tool = Tool::Move;
    s.pointer_down(1, 2).unwrap();
    s.pointer_move(-10, 2).unwrap(); // tentativa para fora à esquerda
    s.pointer_up().unwrap();
    assert_eq!(
        s.active_pixels().to_vec(),
        original,
        "borda esquerda clampa"
    );
    s.pointer_down(1, 2).unwrap();
    s.pointer_move(20, 2).unwrap(); // clampa em x=3 (largura 6 - 3)
    s.pointer_up().unwrap();
    assert_eq!(s.selection.unwrap().x, 3);
    assert_eq!(pixel(&s, 3, 2), 7);
    assert_eq!(pixel(&s, 5, 2), 7);
    // Escape/cancelar não deixa pixel apagado/duplicado.
    s.pointer_down(4, 2).unwrap();
    s.pointer_move(1, 5).unwrap();
    assert!(s.cancel_gesture());
    assert_eq!(pixel(&s, 3, 2), 7);
    assert_eq!(pixel(&s, 4, 2), 7);
    assert_eq!(pixel(&s, 5, 2), 7);
    assert_eq!(pixel(&s, 1, 5), TRANSPARENT);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn document_switch_during_pending_move_cancels_without_duplicates() {
    let (dir, mut s) = open("move-switch", 6, 4);
    s.set_color(4).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(1, 1).unwrap();
    s.pointer_up().unwrap();
    s.add_frame().unwrap();
    s.set_active_frame(0).unwrap();
    let frame0 = s.composite(0);
    s.selection = Some(Selection {
        x: 1,
        y: 1,
        w: 1,
        h: 1,
    });
    s.tool = Tool::Move;
    s.pointer_down(1, 1).unwrap();
    s.pointer_move(4, 2).unwrap();
    assert_ne!(s.composite(0), frame0, "preview em andamento");
    s.set_active_frame(1).unwrap(); // troca de frame/documento cancela
    assert_eq!(s.composite(0), frame0, "frame 0 restaurado");
    assert!(s.composite(1).iter().all(|&p| p == TRANSPARENT));
    assert_eq!(
        s.history.undo_count(),
        2,
        "traço inicial + adicionar frame; move cancelado"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn copy_region_between_frames_is_one_undo_step_and_leaves_other_frames() {
    let (dir, mut s) = open("copy-frames", 6, 4);
    s.set_color(8).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(0, 0).unwrap();
    s.pointer_move(1, 1).unwrap();
    s.pointer_up().unwrap();
    let frame0_before = s.composite(0);
    s.add_frame().unwrap(); // frame 1 vazio
    s.add_frame().unwrap(); // frame 2 vazio
    s.set_active_frame(0).unwrap();
    s.selection = Some(Selection {
        x: 0,
        y: 0,
        w: 2,
        h: 2,
    });
    s.copy_selection().unwrap();
    s.paste_to_frame(1, 3, 1).unwrap();
    assert_eq!(s.composite(0), frame0_before, "frame 0 intacto");
    assert!(
        s.composite(2).iter().all(|&p| p == TRANSPARENT),
        "frame 2 intacto"
    );
    assert_eq!(s.frames[1][0][9], 8, "pixel colado no frame 1");
    let count = s.history.undo_count();
    s.undo().unwrap();
    assert!(s.composite(1).iter().all(|&p| p == TRANSPARENT));
    assert_eq!(
        s.history.undo_count(),
        count - 1,
        "colagem foi um comando único"
    );
    // Paleta mudou depois da cópia: colagem recusada com diagnóstico.
    s.palette_edit_for_test();
    s.selection = Some(Selection {
        x: 0,
        y: 0,
        w: 2,
        h: 2,
    });
    let err = s.paste_to_frame(1, 0, 0).unwrap_err();
    assert_eq!(err.code, "E153");
    std::fs::remove_dir_all(&dir).ok();
}

trait PaletteEditForTest {
    fn palette_edit_for_test(&mut self);
}

impl PaletteEditForTest for editor_core::EditSession {
    fn palette_edit_for_test(&mut self) {
        let mut palette = self.doc.palette.clone();
        palette.colors[1].r ^= 0xff;
        self.doc.palette = palette;
    }
}
