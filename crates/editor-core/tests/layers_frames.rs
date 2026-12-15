//! ENG-07-06/07: camadas, frames, onion skin, timeline e preview por ticks.
mod common;

use assets::{LoopMode, TimelineTag};
use common::{blank_project, open};
use editor_core::{EditSession, OnionSkin, TRANSPARENT, Tool};

#[test]
fn layers_persist_roundtrip_and_runtime_png_is_composition_without_ghosts() {
    let dir = blank_project("layers", 4, 4);
    let mut s = EditSession::open(&dir, "hero").unwrap();
    s.set_color(2).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(0, 0).unwrap();
    s.pointer_up().unwrap();
    let base = s.active_layer;
    let top = s.add_layer("top").unwrap();
    assert_eq!(top, base + 1);
    s.set_color(7).unwrap();
    s.pointer_down(1, 1).unwrap();
    s.pointer_up().unwrap();
    s.set_layer_visible(0, false).unwrap();
    let hidden_comp = s.composite_active();
    assert_eq!(
        hidden_comp[0], TRANSPARENT,
        "camada base oculta na composição"
    );
    assert_eq!(hidden_comp[5], 7);
    s.set_layer_visible(0, true).unwrap();
    s.save().unwrap();

    // Reabrir preserva nomes, ordem, visibilidade e pixels das camadas.
    let reopened = EditSession::open(&dir, "hero").unwrap();
    assert_eq!(reopened.layers.len(), 2);
    assert_eq!(reopened.layers[0].name, "base");
    assert_eq!(reopened.layers[1].name, "top");
    assert_eq!(reopened.frames[0][0][0], 2);
    assert_eq!(reopened.frames[0][1][5], 7);
    assert_eq!(reopened.composite(0), s.composite(0));
    // Export de runtime é o PNG derivado (sem estrutura de UI no arquivo).
    let exported =
        assets::load_png(&dir.join("assets/hero.png"), &gfx::Palette::default()).unwrap();
    assert_eq!((exported.width, exported.height), (4, 4));
    assert_eq!(exported.pixels, s.composite(0));
    assert_eq!(
        assets::load_sidecar(&dir.join("assets/hero.png"))
            .unwrap()
            .unwrap()
            .layers
            .len(),
        2
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn layer_order_changes_only_composition_and_undo_restores_order() {
    let (dir, mut s) = open("layer-order", 2, 1);
    s.set_color(1).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(0, 0).unwrap();
    s.pointer_up().unwrap();
    s.add_layer("top").unwrap();
    s.set_color(2).unwrap();
    s.pointer_down(0, 0).unwrap();
    s.pointer_up().unwrap();
    assert_eq!(s.composite(0)[0], 2, "top cobre base");
    let layers_before: Vec<String> = s.layers.iter().map(|l| l.name.clone()).collect();
    let comp_before = s.composite(0);
    s.move_layer(1, 0).unwrap();
    assert_eq!(s.composite(0)[0], 1, "base agora cobre top");
    assert_eq!(s.layers[0].name, "top");
    assert_eq!(
        s.layers[s.active_layer].name, "top",
        "seleção acompanha a camada"
    );
    s.undo().unwrap();
    assert_eq!(
        s.layers.iter().map(|l| l.name.clone()).collect::<Vec<_>>(),
        layers_before
    );
    assert_eq!(s.composite(0), comp_before);
    assert_eq!(s.composite(0)[0], 2);
    s.remove_layer(1).unwrap();
    let err = s.remove_layer(0).unwrap_err();
    assert_eq!(err.code, "E153");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn frames_add_duplicate_remove_reorder_keep_meta_without_dangling_refs() {
    let (dir, mut s) = open("frames", 2, 1);
    s.set_color(1).unwrap();
    s.tool = Tool::Pencil;
    s.pointer_down(0, 0).unwrap();
    s.pointer_up().unwrap();
    s.add_frame().unwrap();
    s.set_color(2).unwrap();
    s.pointer_down(1, 0).unwrap();
    s.pointer_up().unwrap();
    let dup = s.duplicate_frame(1).unwrap();
    assert_eq!(dup, 2);
    assert_eq!(s.frame_count(), 3);
    s.set_animation("walk", 0, 2, 8, LoopMode::Forward).unwrap();
    s.add_timeline_tag("loop", 1, 2, LoopMode::PingPong)
        .unwrap();
    s.set_frame_duration(0, 3).unwrap();
    assert_eq!(s.doc.meta.frames, 3);
    s.move_frame(2, 0).unwrap();
    assert_eq!(s.frame_count(), 3);
    assert!(
        s.doc
            .meta
            .animations
            .iter()
            .all(|a| a.to < s.frame_count() as u32)
    );
    assert!(
        s.doc
            .meta
            .timeline
            .iter()
            .all(|t| t.to < s.frame_count() as u32)
    );
    s.remove_frame(1).unwrap();
    assert_eq!(s.frame_count(), 2);
    assert_eq!(s.doc.meta.frames, 2);
    assert!(
        s.doc
            .meta
            .animations
            .iter()
            .all(|a| a.from <= a.to && a.to < 2)
    );
    assert!(
        s.doc
            .meta
            .timeline
            .iter()
            .all(|t| t.from <= t.to && t.to < 2)
    );
    if !s.doc.meta.frame_durations.is_empty() {
        assert_eq!(s.doc.meta.frame_durations.len(), 2);
    }
    let last = s.remove_frame(1).and_then(|_| s.remove_frame(0));
    assert_eq!(last.unwrap_err().code, "E153");
    s.undo().unwrap();
    s.undo().unwrap();
    assert_eq!(s.frame_count(), 3);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn onion_skin_shows_neighbors_without_entering_export() {
    let (dir, mut s) = open("onion", 3, 1);
    s.tool = Tool::Pencil;
    for frame in 0..3i32 {
        if frame > 0 {
            s.add_frame().unwrap();
        }
        s.set_color(frame as u8 + 1).unwrap();
        s.pointer_down(frame, 0).unwrap();
        s.pointer_up().unwrap();
    }
    s.set_active_frame(1).unwrap();
    let comp = s.composite(1);
    s.set_onion(OnionSkin {
        enabled: true,
        prev: 1,
        next: 1,
    });
    let onion = s.onion_layers();
    assert_eq!(onion.len(), 2);
    assert_eq!(onion[0].offset, -1);
    assert_eq!(onion[0].pixels[0], 1, "frame anterior aparece no preview");
    assert_eq!(onion[1].offset, 1);
    assert_eq!(onion[1].pixels[2], 3, "frame seguinte aparece no preview");
    assert_eq!(s.composite(1), comp, "onion não altera pixels salvos");
    s.save().unwrap();
    let exported =
        assets::load_png(&dir.join("assets/hero.png"), &gfx::Palette::default()).unwrap();
    assert_eq!(exported.width, 9, "3 frames em tira horizontal");
    assert_eq!(
        &exported.pixels[3..6],
        &s.composite(1)[..],
        "export só tem frames reais"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn timeline_tags_validate_and_invalid_tags_are_refused_on_save() {
    let (dir, mut s) = open("tags", 4, 1);
    for _ in 0..2 {
        s.add_frame().unwrap();
    }
    s.add_timeline_tag("loop", 0, 2, LoopMode::Forward).unwrap();
    let err = s
        .add_timeline_tag("bad", 2, 1, LoopMode::Forward)
        .unwrap_err();
    assert_eq!(err.code, "E153");
    let err = s
        .update_timeline_tag("loop", 0, 9, LoopMode::Once)
        .unwrap_err();
    assert_eq!(err.code, "E153");
    let err = s
        .add_timeline_tag("loop", 0, 1, LoopMode::Once)
        .unwrap_err();
    assert_eq!(err.code, "E153");
    s.update_timeline_tag("loop", 0, 1, LoopMode::PingPong)
        .unwrap();
    assert_eq!(s.doc.meta.timeline[0].mode, LoopMode::PingPong);
    s.save().unwrap();
    // Tag inválida injetada não passa no salvamento.
    s.doc.meta.timeline.push(TimelineTag {
        name: "dangling".into(),
        from: 1,
        to: 9,
        mode: LoopMode::Forward,
    });
    assert_eq!(s.save().unwrap_err().code, "E153");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn preview_by_ticks_uses_shared_animation_evaluator() {
    let dir = blank_project("anim", 3, 1);
    let mut s = EditSession::open(&dir, "hero").unwrap();
    s.tool = Tool::Pencil;
    s.set_color(1).unwrap();
    s.pointer_down(0, 0).unwrap();
    s.pointer_up().unwrap();
    s.add_frame().unwrap();
    s.set_color(2).unwrap();
    s.pointer_down(1, 0).unwrap();
    s.pointer_up().unwrap();
    s.add_frame().unwrap();
    s.set_color(3).unwrap();
    s.pointer_down(2, 0).unwrap();
    s.pointer_up().unwrap();
    s.set_frame_duration(0, 2).unwrap();
    s.set_frame_duration(1, 3).unwrap();
    s.set_frame_duration(2, 1).unwrap();
    s.set_animation("walk", 0, 2, 8, LoopMode::PingPong)
        .unwrap();
    for tick in 0..20u64 {
        for anim in [None, Some("walk")] {
            let shared = assets::sample_animation(&s.doc.meta, anim, tick).unwrap();
            let preview = s.preview_at_tick(anim, tick).unwrap();
            assert_eq!(preview.sample, shared, "mesmo frame no mesmo tick");
            assert_eq!(preview.preview.width, 3);
            assert_eq!(preview.preview.pixels, s.composite(shared.frame as usize));
        }
    }
    let ping = assets::sample_animation(&s.doc.meta, Some("walk"), 4).unwrap();
    assert_eq!(ping.frame, 1, "0,1,2,1 com durações 2,3,1");
    let once = LoopMode::Once;
    s.set_animation("intro", 0, 2, 8, once).unwrap();
    let last = assets::sample_animation(&s.doc.meta, Some("intro"), 10_000).unwrap();
    assert_eq!(last.frame, 2, "once segura no último frame");
    std::fs::remove_dir_all(&dir).ok();
}
