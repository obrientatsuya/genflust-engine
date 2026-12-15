//! ENG-07-10/11: histórico sem teto, limite real, salvar atômico/conflito,
//! recorte de tileset, mapa e autotile básico.
mod common;

use assets::{Autotile, AutotileRule, TileMap};
use common::{blank_project, open, project_with, write};
use editor_core::{ConflictPolicy, EditSession, TileMapSession, Tool, open_sprite};

#[test]
fn history_has_no_fixed_step_cap_and_reports_real_memory_limit() {
    let (dir, mut s) = open("history", 20, 20);
    s.tool = Tool::Pencil;
    for i in 0..300usize {
        s.set_color((i % 31) as u8 + 1).unwrap();
        let x = (i % 20) as i32;
        let y = (i / 20) as i32;
        s.pointer_down(x, y).unwrap();
        s.pointer_up().unwrap();
    }
    assert_eq!(s.history.undo_count(), 300, "sem teto artificial de passos");
    assert!(s.history.bytes_used() > 0);
    while s.history.can_undo() {
        s.undo().unwrap();
    }
    assert!(
        s.active_pixels()
            .iter()
            .all(|&p| p == editor_core::TRANSPARENT)
    );
    // Limite real de memória é comunicado e a edição é revertida.
    let (dir2, mut small) = open("history-limit", 64, 64);
    small.set_history_limit(256);
    small.set_color(4).unwrap();
    small.tool = Tool::Pencil;
    small.pointer_down(0, 0).unwrap();
    let err = small.pointer_up().unwrap_err();
    assert_eq!(err.code, "E157");
    assert!(
        err.msg.contains("limite") && err.msg.contains("bytes"),
        "{}",
        err.msg
    );
    assert_eq!(small.active_pixels()[0], editor_core::TRANSPARENT);
    // Novo edit após undo limpa redo.
    let (dir3, mut r) = open("history-redo", 4, 4);
    r.set_color(1).unwrap();
    r.tool = Tool::Pencil;
    r.pointer_down(0, 0).unwrap();
    r.pointer_up().unwrap();
    r.undo().unwrap();
    assert!(r.history.can_redo());
    r.set_color(2).unwrap();
    r.pointer_down(1, 1).unwrap();
    r.pointer_up().unwrap();
    assert!(!r.history.can_redo());
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&dir2).ok();
    std::fs::remove_dir_all(&dir3).ok();
}

#[test]
fn external_edit_conflict_is_detected_and_reconciled_or_overwritten_explicitly() {
    let (dir, mut s) = open("conflict", 2, 2);
    s.set_color(6).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(0, 0).unwrap();
    s.pointer_up().unwrap();
    s.save().unwrap();
    let sidecar_path = dir.join("assets/hero.toml");
    let agent = std::fs::read_to_string(&sidecar_path)
        .unwrap()
        .replace("tags = []", "tags = [\"agente\"]");
    assert!(agent.contains("agente"));
    write(&dir, "assets/hero.toml", &agent);
    s.set_color(7).unwrap();
    s.pointer_down(1, 1).unwrap();
    s.pointer_up().unwrap();
    let err = s.save().unwrap_err();
    assert_eq!(err.code, "E154");
    assert!(
        err.msg.contains("externa") || err.msg.contains("concorrente"),
        "{}",
        err.msg
    );
    assert!(
        std::fs::read_to_string(&sidecar_path)
            .unwrap()
            .contains("agente"),
        "mudança do agente preservada no disco"
    );
    // Conciliação explícita: recarrega o texto do agente e mantém ao salvar.
    s.reload_external().unwrap();
    assert_eq!(s.doc.meta.tags, vec!["agente"]);
    s.set_color(7).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(1, 1).unwrap();
    s.pointer_up().unwrap();
    s.save().unwrap();
    assert!(
        std::fs::read_to_string(&sidecar_path)
            .unwrap()
            .contains("agente")
    );

    // Overwrite explícito sobrescreve a edição externa.
    let (dir2, mut t) = open("conflict-force", 2, 2);
    t.save().unwrap();
    write(
        &dir2,
        "assets/hero.toml",
        "frames = 1\nfps = 8\ntags = [\"outro\"]\n",
    );
    t.set_color(3).unwrap();
    t.pointer_down(0, 0).unwrap();
    t.pointer_up().unwrap();
    assert_eq!(t.save().unwrap_err().code, "E154");
    t.save_with(ConflictPolicy::Overwrite).unwrap();
    assert!(
        !std::fs::read_to_string(dir2.join("assets/hero.toml"))
            .unwrap()
            .contains("outro")
    );
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&dir2).ok();
}

#[test]
fn tileset_crop_validates_bounds_and_roundtrips_sidecar() {
    let (dir, mut s) = open("tileset-crop", 16, 16);
    let grid = s.set_tileset(8, 8, 0, 0, 0, 0).unwrap();
    assert_eq!((grid.cols, grid.rows, grid.count()), (2, 2, 4));
    assert_eq!(
        grid.tile_rect(&s.doc.meta.tileset.clone().unwrap(), 3)
            .unwrap(),
        (8, 8, 8, 8)
    );
    assert_eq!(
        grid.tile_rect(&s.doc.meta.tileset.clone().unwrap(), 4)
            .unwrap_err()
            .code,
        "E153"
    );
    // Recorte inválido não altera metadado nem referencia pixel fora do PNG.
    assert_eq!(s.set_tileset(17, 17, 0, 0, 0, 0).unwrap_err().code, "E153");
    assert_eq!(s.set_tileset(8, 8, 0, 0, 0, 9).unwrap_err().code, "E153");
    assert_eq!(s.doc.meta.tileset.as_ref().unwrap().tile_width, 8);
    let grid2 = s.set_tileset(8, 8, 0, 0, 0, 1).unwrap();
    assert_eq!(grid2.count(), 3);
    s.save().unwrap();
    let reopened = EditSession::open(&dir, "hero").unwrap();
    assert_eq!(reopened.doc.meta.tileset.unwrap().first_index, 1);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn tilemap_paints_autotiles_deterministically_and_saves_shared_data() {
    let dir = project_with(
        "tilemap",
        16,
        16,
        &[1; 16 * 16],
        "[tileset]\ntile_width = 8\ntile_height = 8\nmargin_x = 0\nmargin_y = 0\nspacing = 0\nfirst_index = 0\n",
    );
    let mut map = TileMapSession::create(&dir, "level", "hero", 4, 4).unwrap();
    assert_eq!(map.tileset_count().unwrap(), 4);
    map.paint_cell(0, 0, 2).unwrap();
    map.erase_cell(0, 0).unwrap();
    assert_eq!(map.paint_cell(0, 0, 9).unwrap_err().code, "E153");
    assert_eq!(map.paint_cell(9, 0, 1).unwrap_err().code, "E153");
    map.map.autotile.push(Autotile {
        name: "grass".into(),
        base: 1,
        rules: vec![
            AutotileRule {
                neighbors: vec![],
                tile: 4,
            },
            AutotileRule {
                neighbors: vec!["north".into()],
                tile: 2,
            },
        ],
    });
    // Mesma vizinhança (nenhum vizinho do grupo) => mesma variante (4).
    map.paint_autotile(0, 0, "grass").unwrap();
    map.paint_autotile(3, 3, "grass").unwrap();
    assert_eq!(map.map.tiles[0], 4);
    assert_eq!(map.map.tiles[15], 4);
    // Vizinhança declarada north => variante 2; vizinhança sem regra => aviso.
    let warnings = map.paint_autotile(0, 1, "grass").unwrap();
    assert_eq!(map.map.tiles[4], 2, "vizinho em (0,0) fica ao norte");
    assert!(!warnings.is_empty(), "regra incompleta gera aviso");
    let saved_warnings = map.save().unwrap();
    assert!(!saved_warnings.is_empty());
    let path = dir.join("maps/level.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("tileset = \"hero\""), "{text}");
    let reopened = TileMapSession::open(&dir, "level").unwrap();
    assert_eq!(reopened.map.tiles, map.map.tiles);
    assert_eq!(reopened.map.width, 4);
    // Validação direta pelo tipo compartilhado do runtime.
    let parsed: TileMap = assets::load_tilemap(&path).unwrap();
    assert_eq!(parsed.tiles.len(), 16);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn saved_asset_replaces_placeholder_and_reopens_cleanly() {
    let dir = blank_project("flow", 4, 4);
    let mut s = editor_core::EditSession::open(&dir, "hero").unwrap();
    s.set_color(12).unwrap();
    s.tool = Tool::RectFilled;
    s.pointer_down(0, 0).unwrap();
    s.pointer_move(3, 3).unwrap();
    s.pointer_up().unwrap();
    s.save().unwrap();
    let doc = open_sprite(&dir, "hero").unwrap();
    assert_eq!((doc.width, doc.height), (4, 4));
    assert!(
        doc.pixels.iter().all(|&p| p == 12),
        "placeholder substituído por arte real"
    );
    let check = assets::load_sidecar(&dir.join("assets/hero.png"))
        .unwrap()
        .unwrap();
    assert_eq!(check.frames, 1);
    assert!(check.image_hash.is_some());
    std::fs::remove_dir_all(&dir).ok();
}
