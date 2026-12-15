//! ENG-08-01..03: editor de VFX, curvas, gradiente, tela/tween e composição.
mod common;

use std::collections::BTreeMap;

use common::{blank_project, write};
use ecs::World;
use editor_core::{ConflictPolicy, CurveProperty, VfxSession};
use juice::{Juice, ScreenKind, Shape, TimeDomain, TweenSpec, VfxPreviewSim};

fn vfx_project(name: &str, features: &[&str]) -> std::path::PathBuf {
    let dir = blank_project(name, 8, 8);
    let list = features
        .iter()
        .map(|f| format!("\"{f}\""))
        .collect::<Vec<_>>()
        .join(", ");
    write(
        &dir,
        "engine.toml",
        &format!("name = \"vfx\"\nfeatures = [{list}]\n"),
    );
    dir
}

#[test]
fn editor_saves_effect_that_runtime_reproduces_without_divergence() {
    let dir = vfx_project("vfx-parity", &["juice", "audio"]);
    let mut s = VfxSession::open(&dir, "explosion").unwrap();
    assert_eq!(s.doc.name, "explosion");
    s.set_seed(7).unwrap();
    s.set_emitter_count(0, 24).unwrap();
    s.set_emitter_gravity(0, 120.0).unwrap();
    s.set_emitter_lifetime(0, 0.3, 0.6).unwrap();
    s.set_emitter_speed(0, 20.0, 60.0).unwrap();
    s.set_emitter_rotation(0, [0.0, 180.0], [30.0, 120.0])
        .unwrap();
    s.set_emitter_shape(0, Shape::Cone).unwrap();
    s.set_gradient_colors(vec![11, 8, 10]).unwrap();
    s.save().unwrap();
    assert!(dir.join("vfx/explosion.toml").is_file());
    let reopened = VfxSession::open_existing(&dir, "explosion").unwrap();
    assert_eq!(
        reopened.doc, s.doc,
        "roundtrip TOML preserva identidade/valores"
    );
    assert_eq!(reopened.doc.emitters[0].count, 24);

    let mut a = VfxPreviewSim::new(s.doc.clone(), (160.0, 90.0));
    let mut b = VfxPreviewSim::new(s.doc.clone(), (160.0, 90.0));
    a.trigger().unwrap();
    b.trigger().unwrap();
    let mut last = a.frame();
    for _ in 0..24 {
        last = a.step(1.0 / 60.0);
        let other = b.step(1.0 / 60.0);
        assert_eq!(last.hash, other.hash, "mesmo seed/efeito = mesmos frames");
    }
    // Runtime `Juice` com o mesmo TOML reproduz o mesmo estado.
    let mut juice = Juice::new();
    juice.set_audio_available(true);
    let mut effects = BTreeMap::new();
    effects.insert(s.doc.name.clone(), s.doc.clone());
    juice.set_effects(effects);
    juice.fx("explosion", 160.0, 90.0).unwrap();
    let mut world = World::new();
    for _ in 0..24 {
        let _ = juice.step_mode(1.0 / 60.0, &mut world);
    }
    assert_eq!(juice.particles.len(), last.particles.len());
    for (p1, p2) in juice.particles.iter().zip(last.particles.iter()) {
        assert!((p1.x - p2.x).abs() < 1e-4 && (p1.y - p2.y).abs() < 1e-4);
        assert_eq!(p1.color, p2.color);
        assert!((p1.size - p2.size).abs() < 1e-4);
    }
    assert_eq!(
        juice.shake.as_ref().map(|s| s.total),
        last.shake.as_ref().map(|s| s.total)
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn emitter_ranges_are_validated_and_cost_is_bounded() {
    let dir = vfx_project("vfx-ranges", &["juice"]);
    let mut s = VfxSession::open(&dir, "boom").unwrap();
    let before = s.doc.clone();
    assert_eq!(s.set_emitter_count(0, 0).unwrap_err().code, "E160");
    assert_eq!(s.set_emitter_count(0, 300).unwrap_err().code, "E160");
    assert_eq!(s.set_emitter_gravity(0, 1000.0).unwrap_err().code, "E160");
    assert_eq!(
        s.set_emitter_lifetime(0, 0.5, 0.1).unwrap_err().code,
        "E160"
    );
    assert_eq!(s.set_emitter_speed(0, -1.0, 10.0).unwrap_err().code, "E160");
    assert_eq!(
        s.set_emitter_emission(0, false, true, 0.0, 1.0, false)
            .unwrap_err()
            .code,
        "E160"
    );
    assert_eq!(
        s.doc, before,
        "entrada inválida não altera documento/preview"
    );
    for _ in 0..3 {
        s.add_emitter().unwrap();
    }
    assert_eq!(s.add_emitter().unwrap_err().code, "E160");
    // Carga hostil limitada: 256 partículas x 3 bursts => teto 512 + dropped.
    let mut maxed = VfxSession::open(&dir, "maxed").unwrap();
    maxed.set_emitter_count(0, 256).unwrap();
    maxed.save().unwrap();
    let mut sim = VfxPreviewSim::new(maxed.doc.clone(), (160.0, 90.0));
    for _ in 0..4 {
        sim.trigger().unwrap();
        for _ in 0..3 {
            let frame = sim.step(1.0 / 60.0);
            assert!(frame.particles.len() <= 512);
        }
    }
    let cost = sim.cost();
    assert!(
        cost.saturated(),
        "descarte/limite visível no custo: {cost:?}"
    );
    assert!(cost.dropped > 0);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn burst_and_continuous_preview_are_deterministic_with_manual_trigger_and_loop() {
    let dir = vfx_project("vfx-continuous", &["juice"]);
    let mut s = VfxSession::open(&dir, "stream").unwrap();
    s.set_emitter_emission(0, false, true, 60.0, 0.25, false)
        .unwrap();
    s.set_preview_loop(true);
    s.trigger_preview().unwrap();
    let frames: Vec<u64> = (0..20).map(|_| s.preview_step(1.0 / 60.0).hash).collect();
    s.preview_reset();
    s.trigger_preview().unwrap();
    let again: Vec<u64> = (0..20).map(|_| s.preview_step(1.0 / 60.0).hash).collect();
    assert_eq!(
        frames, again,
        "preview reiniciado com mesma seed = mesmos frames"
    );
    assert!(
        !s.preview_frame().particles.is_empty(),
        "emissão contínua ativa"
    );
    s.save().unwrap();
    let reopened = VfxSession::open_existing(&dir, "stream").unwrap();
    assert!(reopened.doc.emitters[0].continuous);
    assert_eq!(reopened.doc.emitters[0].rate, 60.0);
    assert!(s.doc.validate().is_ok());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn curves_keyframes_tangents_duplicate_time_undo_and_clipping() {
    let dir = vfx_project("vfx-curves", &["juice"]);
    let mut s = VfxSession::open(&dir, "curve_effect").unwrap();
    let replaced = s
        .set_curve_key(CurveProperty::Size, 0.0, 3.0, None, None)
        .unwrap();
    assert!(replaced, "mesmo t substitui valor explicitamente");
    assert_eq!(s.curve(CurveProperty::Size).keys.len(), 2);
    let dup = s
        .set_curve_key(CurveProperty::Size, 0.5, 2.0, None, Some(0.0))
        .unwrap();
    assert!(!dup);
    let dup2 = s
        .set_curve_key(CurveProperty::Size, 0.5, 2.5, None, Some(0.0))
        .unwrap();
    assert!(
        dup2,
        "tempo duplicado segue regra explícita sem duplicar chave"
    );
    assert_eq!(s.curve(CurveProperty::Size).keys.len(), 3);
    let err = s
        .move_curve_key(CurveProperty::Size, 1, 0.0, 2.0)
        .unwrap_err();
    assert_eq!(err.code, "E160");
    let err = s
        .set_curve_key(CurveProperty::Size, 1.0, 99.0, None, None)
        .unwrap_err();
    assert_eq!(err.code, "E160");
    let err = s
        .set_curve_key(CurveProperty::Alpha, 0.5, 2.0, None, None)
        .unwrap_err();
    assert_eq!(err.code, "E160");
    assert!(s.move_curve_key(CurveProperty::Size, 1, 0.75, 1.0).is_ok());
    let (lo, hi) = s.curve_bounds(CurveProperty::Size, 32);
    assert!(lo >= 0.1 && hi <= 16.0 && lo <= hi);
    let keys_after = s.curve(CurveProperty::Size).keys.len();
    s.undo().unwrap();
    assert_eq!(s.curve(CurveProperty::Size).keys.len(), keys_after);
    assert!(s.curve(CurveProperty::Alpha).keys.len() >= 2);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn gradient_only_uses_palette_indices_and_supported_policy() {
    let dir = vfx_project("vfx-gradient", &["juice"]);
    let mut s = VfxSession::open(&dir, "grad").unwrap();
    assert_eq!(s.set_gradient_colors(vec![]).unwrap_err().code, "E160");
    assert_eq!(s.set_gradient_colors(vec![1, 99]).unwrap_err().code, "E160");
    assert_eq!(
        s.set_gradient_colors(vec![1, 2, 3, 4, 5, 6, 7, 8, 9])
            .unwrap_err()
            .code,
        "E160"
    );
    s.set_gradient_colors(vec![1, 2, 7, 8]).unwrap();
    let g = &s.doc.gradient;
    assert_eq!(g.policy, juice::GradientPolicy::Step);
    for i in 0..=10 {
        let color = g.sample(i as f32 / 10.0);
        assert!(
            g.colors.contains(&color),
            "gradiente não cria cor fora da paleta"
        );
    }
    s.add_gradient_color(10).unwrap();
    assert_eq!(s.doc.gradient.colors.len(), 5);
    s.remove_gradient_color(4).unwrap();
    assert_eq!(s.doc.gradient.colors.len(), 4);
    s.move_curve_key(CurveProperty::Size, 0, 0.1, 2.0).unwrap();
    s.save().unwrap();
    let text = std::fs::read_to_string(dir.join("vfx/grad.toml")).unwrap();
    assert!(text.contains("policy = \"step\""), "{text}");
    assert!(!text.contains("##"), "TOML guarda índices, não cores hex");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn undo_conflict_and_external_edit_are_explicit() {
    let dir = vfx_project("vfx-conflict", &["juice"]);
    let mut s = VfxSession::open(&dir, "conf").unwrap();
    s.set_curve_key(CurveProperty::Alpha, 0.5, 0.9, None, None)
        .unwrap();
    s.save().unwrap();
    let path = dir.join("vfx/conf.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    let agent = text
        .replace("value = 18.0", "value = 22.0")
        .replace("count = 18", "count = 22");
    assert_ne!(agent, text);
    std::fs::write(&path, &agent).unwrap();
    s.set_curve_key(CurveProperty::Alpha, 0.4, 0.8, None, None)
        .unwrap();
    let err = s.save().unwrap_err();
    assert_eq!(err.code, "E154");
    assert!(std::fs::read_to_string(&path).unwrap().contains("22"));
    s.reload_external().unwrap();
    assert_eq!(s.doc.emitters[0].count, 22, "mudança do agente preservada");
    s.save().unwrap();
    let forced = VfxSession::open_existing(&dir, "conf").unwrap();
    std::fs::write(
        &path,
        "schema = 1\nname = \"conf\"\n[[emitter]]\ncount = 3\n",
    )
    .unwrap();
    let mut f = VfxSession::open_existing(&dir, "conf").unwrap();
    assert_eq!(f.doc.emitters[0].count, 3);
    assert!(forced.doc.emitters[0].count == 22);
    std::fs::write(
        &path,
        "schema = 1\nname = \"conf\"\n[[emitter]]\ncount = 4\n",
    )
    .unwrap();
    f.set_emitter_count(0, 5).unwrap();
    assert_eq!(f.save().unwrap_err().code, "E154");
    f.save_with(ConflictPolicy::Overwrite).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("count = 5")
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn screen_profiles_tween_composition_and_dependencies_are_validated() {
    let dir = vfx_project("vfx-compose", &["juice"]);
    let mut s = VfxSession::open(&dir, "combo").unwrap();
    s.set_screen(Some(juice::ScreenSpec::default())).unwrap();
    assert_eq!(s.screen_domain(), Some(TimeDomain::Presentation));
    assert!(!s.affects_simulation());
    s.set_screen_kind(ScreenKind::Hitstop).unwrap();
    assert_eq!(s.screen_domain(), Some(TimeDomain::Simulation));
    assert!(s.affects_simulation());
    assert_eq!(s.set_screen_amplitude(100.0).unwrap_err().code, "E160");
    assert_eq!(s.set_screen_duration(0.0).unwrap_err().code, "E160");
    let bad_tween = TweenSpec {
        property: "bogus".into(),
        ..TweenSpec::default()
    };
    assert_eq!(s.set_tween(Some(bad_tween)).unwrap_err().code, "E160");
    s.set_tween(Some(TweenSpec::default())).unwrap();
    assert_eq!(s.set_tween_property("bogus").unwrap_err().code, "E160");
    assert_eq!(s.doc.tween.as_ref().unwrap().property, "hp");
    s.set_tween_ease("inout").unwrap();
    s.set_emitter_delay(0, 0.2).unwrap();
    s.set_screen_delay(0.1).unwrap();
    s.add_sound(juice::SoundSpec::default()).unwrap();
    let plan = s.composition_plan();
    assert!(plan.iter().any(|p| p.kind == "sound" && p.delay == 0.0));
    assert!(plan.iter().any(|p| p.kind == "screen" && p.delay == 0.1));
    assert!(plan.iter().any(|p| p.kind == "emitter" && p.delay == 0.2));
    assert!(plan.iter().any(|p| p.kind == "tween"));
    // Projeto sem audio: dependência faltante aparece no inspetor.
    assert!(!s.issues.is_empty());
    assert_eq!(s.issues[0].code, "E161");
    s.set_emitter_texture(0, Some("missing_tex".into()))
        .unwrap();
    assert!(s.issues.iter().any(|i| i.msg.contains("missing_tex")));
    s.set_emitter_texture(0, None).unwrap();
    let missing_err = match VfxSession::open_existing(&dir, "nao_existe") {
        Ok(_) => panic!("não deveria abrir efeito inexistente"),
        Err(err) => err,
    };
    assert_eq!(missing_err.code, "E151");
    s.trigger_preview().unwrap();
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn saved_effect_comment_can_be_edited_by_agent_and_reloaded() {
    let dir = vfx_project("vfx-human-agent", &["juice", "audio"]);
    let mut s = VfxSession::open(&dir, "iter").unwrap();
    s.set_emitter_count(0, 18).unwrap();
    s.add_sound(juice::SoundSpec::default()).unwrap();
    s.save().unwrap();
    let path = dir.join("vfx/iter.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    let edited = text
        .replace("count = 18", "count = 32")
        .replace("volume = 0.8", "volume = 0.5");
    std::fs::write(&path, edited).unwrap();
    let reloaded = VfxSession::open_existing(&dir, "iter").unwrap();
    assert_eq!(reloaded.doc.emitters[0].count, 32);
    assert_eq!(reloaded.doc.sounds[0].volume, 0.5);
    assert_eq!(reloaded.doc.name, "iter");
    assert!(
        reloaded.issues.is_empty(),
        "deps completas: {:?}",
        reloaded.issues
    );
    let mut p = VfxPreviewSim::new(reloaded.doc.clone(), (160.0, 90.0));
    p.trigger().unwrap();
    let f1 = p.step(1.0 / 60.0);
    let mut p2 = VfxPreviewSim::new(reloaded.doc.clone(), (160.0, 90.0));
    p2.trigger().unwrap();
    let f2 = p2.step(1.0 / 60.0);
    assert_eq!(f1.hash, f2.hash);
    std::fs::remove_dir_all(&dir).ok();
}
