//! ENG-08-04..07: contratos painel/fx, temas, feedback semântico, som,
//! timeline, time-lapse e dashboard visual do Live View.
use api::{ObservationEvent, Value};
use events::EventBus;
use gfx::Framebuffer;
use live::timelapse::{Revision, SessionPackage, playback_plan};
use live::{Category, LiveRegistry, LiveView, MAX_EFFECTS, MAX_FEED, Theme, render};

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-live8-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn ev(seq: u64, tick: u64, kind: &str) -> ObservationEvent {
    ObservationEvent {
        kind: kind.into(),
        tick,
        origin: "test".into(),
        sequence: seq,
        payload: Value::map(vec![
            ("name".into(), Value::s("player")),
            ("msg".into(), Value::s("ok")),
            ("id".into(), Value::i(42)),
        ]),
    }
}

#[test]
fn semantic_reactions_cover_categories_with_consistent_icons_and_short_effects() {
    let mut view = LiveView::new(Theme::default(), false);
    let kinds = [
        "file_changed",
        "reload",
        "check_ok",
        "check_fail",
        "test_pass",
        "test_fail",
        "error",
        "sprite_missing",
        "entity_spawned",
        "entity_removed",
        "state_changed",
        "task_done",
        "scene_changed",
        "playtest",
        "run_started",
        "message",
        "event",
    ];
    for (i, kind) in kinds.iter().enumerate() {
        assert!(view.on_observation(&ev(i as u64, i as u64, kind)));
    }
    assert_eq!(view.processed_events(), kinds.len() as u64);
    assert!(view.feed().len() <= MAX_FEED);
    assert!(view.effects().len() <= MAX_EFFECTS);
    for item in view.feed() {
        let spec = live::spec(&item.kind);
        assert_eq!(item.role, spec.role.as_str());
        assert_eq!(item.icon, spec.icon);
        assert_eq!(item.color, view.theme().color(spec.role));
        assert!(!item.category.is_empty());
    }
    for effect in view.effects() {
        assert!(effect.duration_ms <= 400 && effect.remaining_ms <= 400);
    }
    // Calm: efeitos ≤160ms, sem shake; moldura 1px nunca cobre o interior.
    let mut calm = LiveView::new(Theme::default(), true);
    calm.on_observation(&ev(0, 0, "check_fail"));
    calm.on_observation(&ev(1, 1, "check_ok"));
    assert!(
        calm.effects()
            .iter()
            .all(|e| e.duration_ms <= 160 && !e.shake)
    );
    let mut fb = Framebuffer::new();
    fb.clear(5);
    view.paint_border(&mut fb);
    let color = view.border_color().unwrap();
    assert_eq!(fb.pixels()[0], color);
    assert_eq!(fb.pixels()[100 * 320 + 100], 5, "interior do jogo intacto");
    view.tick_ms(500);
    assert!(view.effects().is_empty());
}

#[test]
fn theme_loader_reports_invalid_fields_and_keeps_legible_fallback() {
    let dir = scratch("theme");
    std::fs::write(
        dir.join("partial.toml"),
        "name = \"partial\"\nbg = 0\nok = 99\nfont = \"weird\"\nintensity = 9\nunknown = 1\n",
    )
    .unwrap();
    let (theme, warnings) = Theme::load_report(&dir, "partial.toml").unwrap();
    assert_eq!(theme.name, "partial");
    assert_eq!(theme.ok, 11, "fallback legível");
    assert_eq!(theme.font, "bitmap_5x7");
    assert_eq!(theme.intensity, 2);
    assert_eq!(theme.text, 7);
    theme.validate().unwrap();
    for needle in ["ok", "font", "intensity", "desconhecido"] {
        assert!(
            warnings.iter().any(|w| w.contains(needle)),
            "faltou warning {needle}: {warnings:?}"
        );
    }
    let (high, hw) = Theme::load_report(&dir, "high_contrast").unwrap();
    assert!(high.validate().is_ok());
    assert!(high.contrast_ratio(high.text) >= 2.0);
    assert!(hw.is_empty());
    assert!(Theme::resolve(&dir, "neon").is_ok());
    assert_eq!(Theme::resolve(&dir, "nope").unwrap_err().code, "E145");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn metrics_combos_and_task_rejection_use_real_events() {
    let mut view = LiveView::new(Theme::default(), false);
    view.on_observation(&ev(0, 10, "check_ok"));
    view.on_observation(&ev(1, 12, "check_ok"));
    view.on_observation(&ev(2, 14, "test_pass"));
    assert_eq!(view.metrics.check_streak, 2);
    assert_eq!(view.metrics.best_check_streak, 2);
    assert_eq!(view.metrics.test_pass_streak, 1);
    assert_eq!(view.metrics.tests_passed, 1);
    assert_eq!(view.metrics.cycles_per_minute(), 1);
    // Erro derruba combo e task_done não celebra tarefa incompleta.
    view.on_observation(&ev(3, 20, "check_fail"));
    view.on_observation(&ev(4, 21, "task_done"));
    assert_eq!(view.metrics.check_streak, 0);
    assert_eq!(view.metrics.test_pass_streak, 0);
    assert_eq!(view.metrics.task_done, 0);
    assert_eq!(view.metrics.rejected_tasks, 1);
    // task_done explícito ok depois de sucesso conta; janela de 1 min expira.
    view.on_observation(&ev(5, 30, "check_ok"));
    view.on_observation(&ev(6, 31, "test_pass"));
    let mut done = ev(7, 32, "task_done");
    done.payload = Value::map(vec![
        ("ok".into(), Value::Bool(true)),
        ("task".into(), Value::s("fase 8")),
    ]);
    view.on_observation(&done);
    assert_eq!(view.metrics.task_done, 1);
    assert_eq!(view.metrics.cycles_per_minute(), 2);
    view.on_observation(&ev(8, 30 + 3605, "state_changed"));
    assert_eq!(view.metrics.cycles_per_minute(), 0, "janela de 60s trim");
    let summary = view.summary_value();
    let Value::Map(items) = summary else {
        panic!("summary map");
    };
    assert!(items.iter().any(|(k, _)| k == "metrics"));
}

#[test]
fn optional_sound_uses_one_timbre_per_role_and_limits_voices() {
    let mut view = LiveView::new(Theme::default(), false).with_sound(true);
    for i in 0..12 {
        view.on_observation(&ev(i, i, "check_ok"));
    }
    assert!(view.sound.played.len() >= 12);
    assert!(view.sound.active.len() <= live::MAX_VOICES);
    assert!(view.sound.dropped > 0, "limite de simultaneidade");
    let ok = view.sound.played[0].clone();
    assert_eq!(ok.role, "ok");
    assert_eq!(ok.timbre, "square");
    let synth_a = ok.synth();
    let synth_b = ok.synth();
    assert!(!synth_a.is_empty());
    assert_eq!(synth_a, synth_b, "síntese determinística");
    // Desligar som não suprime o diagnóstico visual.
    view.sound.set_enabled(false);
    let before = view.feed().len();
    view.on_observation(&ev(99, 99, "test_fail"));
    assert_eq!(view.feed().len().min(MAX_FEED), before.min(MAX_FEED));
    assert!(view.sound.active.is_empty());
    assert_eq!(view.effects().last().unwrap().role, "error");
    let mut muted_view = LiveView::new(Theme::default(), false);
    let played_before = muted_view.sound.played.len();
    muted_view.on_observation(&ev(0, 0, "check_ok"));
    assert_eq!(muted_view.sound.played.len(), played_before);
    assert_eq!(muted_view.effects().len(), 1, "visual continua");
}

#[test]
fn registry_registers_plugins_and_optional_failure_is_diagnosed() {
    let dir = scratch("plugins");
    let plugin = dir.join("plugins/good");
    std::fs::create_dir_all(plugin.join("themes")).unwrap();
    std::fs::write(
        plugin.join("plugin.toml"),
        "schema = 1\nname = \"good\"\nversion = \"1.0.0\"\napi = \"^0.1\"\n[[live]]\nkind = \"panel\"\nid = \"custom_panel\"\ntitle = \"Meu painel\"\nevent = \"check_ok\"\n[[live]]\nkind = \"fx\"\nid = \"custom_fx\"\nrole = \"new\"\nevent = \"check_ok\"\n[[live]]\nkind = \"theme\"\nid = \"custom_theme\"\npath = \"themes/custom.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        plugin.join("themes/custom.toml"),
        "name = \"custom_theme\"\nbg = 0\nsurface = 1\nframe = 14\ntext = 7\nmuted = 6\naccent = 12\nok = 11\nerror = 8\nchange = 10\nnew = 12\nfont = \"compact_3x5\"\nintensity = 2\n",
    )
    .unwrap();
    let mut registry = LiveRegistry::builtin();
    registry.load_project_plugins(&dir).unwrap();
    assert!(registry.panel_ids().contains(&"custom_panel"));
    assert!(registry.fx_ids().contains(&"custom_fx"));
    assert!(registry.theme_names().contains(&"custom_theme"));
    let event = ev(0, 1, "check_ok");
    registry.on_event(&event);
    let ctx = api::PanelContext {
        theme: "custom_theme".into(),
        calm: true,
        tick: 1,
        task: "demo".into(),
        revision: "abc".into(),
    };
    let rendered = registry.render_panels(&ctx);
    let custom = rendered
        .iter()
        .find(|(id, _)| id == "custom_panel")
        .unwrap();
    assert_eq!(custom.1.len(), 1, "filtro por evento");
    assert_eq!(custom.1[0].icon, "check");
    let signals = registry.fx_signals(&event);
    assert!(signals.iter().any(|s| s.role == "new"));

    // Plugin opcional inválido: remove ferramenta e gera diagnóstico.
    let opt = dir.join("plugins/opt");
    std::fs::create_dir_all(&opt).unwrap();
    std::fs::write(
        opt.join("plugin.toml"),
        "schema = 1\nname = \"opt\"\nversion = \"1.0.0\"\napi = \"^0.1\"\noptional = true\n[[live]]\nkind = \"fx\"\nid = \"broken_fx\"\nrole = \"ok\"\n",
    )
    .unwrap();
    registry.load_project_plugins(&dir).unwrap();
    assert!(!registry.fx_ids().contains(&"broken_fx"));
    assert!(
        registry
            .diagnostics
            .iter()
            .any(|d| d.contains("opcional") && d.contains("opt"))
    );
    // Plugin obrigatório inválido falha estruturado.
    let req = dir.join("plugins/req");
    std::fs::create_dir_all(&req).unwrap();
    std::fs::write(
        req.join("plugin.toml"),
        "schema = 1\nname = \"req\"\nversion = \"1.0.0\"\napi = \"^0.1\"\n[[live]]\nkind = \"nope\"\nid = \"x\"\n",
    )
    .unwrap();
    let err = registry.load_project_plugins(&dir).unwrap_err();
    assert_eq!(err.code, "E162");
    // Contrato: render de painel é puro (duas chamadas iguais).
    let again = registry.render_panels(&ctx);
    assert_eq!(rendered.len(), again.len());
    assert!(!registry.fx_signals(&event).is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn timeline_is_bounded_filterable_paginated_and_selects_evidence() {
    let mut view = LiveView::new(Theme::default(), false);
    for i in 0..10 {
        let kind = if i % 2 == 0 { "check_ok" } else { "test_pass" };
        let mut e = ev(i, i / 2, kind);
        e.payload = Value::map(vec![
            ("id".into(), Value::i(i as i64)),
            ("msg".into(), Value::s(format!("detalhe {i}"))),
        ]);
        view.on_observation(&e);
    }
    assert!(view.timeline.len() <= live::MAX_TIMELINE);
    let all = view.timeline.page(None, 2, 1, 3);
    assert_eq!(all.total, 10);
    assert_eq!(all.rows.len(), 3);
    assert!(all.has_more);
    let page2 = view.timeline.page(None, 2, 2, 3);
    assert_eq!(page2.page, 2);
    assert_eq!(page2.rows[0].sequence, 3, "ordem preservada");
    let checks = view.timeline.page(Some(Category::Check), 2, 1, 20);
    assert_eq!(checks.total, 5);
    assert!(checks.rows.iter().all(|r| r.category == "check"));
    let agg = view.timeline.page(None, 1, 1, 20);
    assert!(agg.rows.iter().any(|r| r.aggregated && r.count > 1));
    let selected = view.timeline.select(4).unwrap();
    assert_eq!(selected.event.tick, 2);
    assert_eq!(selected.event.entity.as_deref(), Some("4"));
    assert!(selected.event.evidence.contains("detalhe 4"));
    assert!(!selected.related.is_empty(), "eventos do mesmo tick");
    // Histórico visual limitado: capacidade pequena descarta antigos.
    let mut small = live::Timeline::with_capacity(3);
    let mut reg = LiveRegistry::builtin();
    let _ = &mut reg;
    for i in 0..7 {
        let e = ev(i, i, "state_changed");
        small.push(live::TimelineEvent::from_event(&e, &Theme::default()));
    }
    assert_eq!(small.len(), 3);
    assert_eq!(small.dropped(), 4);
    assert_eq!(small.events().next().unwrap().sequence, 4);
}

#[test]
fn session_package_timelapse_preserves_order_versions_and_gaps() {
    let rev_a = Revision::new("code1", "assets1");
    let rev_b = Revision::new("code2", "assets2");
    let mut pkg = SessionPackage::new("sess", 42, rev_a.clone());
    pkg.add_event(&ev(0, 1, "check_ok"));
    pkg.add_event(&ev(1, 2, "test_pass"));
    pkg.add_input(1, "right", true);
    pkg.add_capture(1, "v1", 10, 1, 1, vec![7], &rev_a);
    pkg.add_capture(2, "v2", 20, 1, 1, vec![8], &rev_b);
    pkg.add_snapshot(2, "out/snap.toml", "abcd");
    assert_eq!(pkg.capture_for_revision(1, &rev_a).unwrap().pixels, vec![7]);
    assert!(
        pkg.capture_for_revision(1, &rev_b).is_none(),
        "nunca reutiliza pixels de revisão futura/diferente"
    );
    let gaps = pkg.gaps(|p| p != "out/snap.toml");
    assert!(gaps.iter().any(|g| g.contains("snapshot ausente")));
    let dir = scratch("pkg");
    let path = dir.join("pkg.json");
    pkg.write(&path).unwrap();
    let read = SessionPackage::read(&path).unwrap();
    assert_eq!(read, pkg);
    let plan = playback_plan(&pkg, 2.0, 1000, |p| p != "out/snap.toml").unwrap();
    assert_eq!(plan.frames.len(), 2);
    assert_eq!(plan.frames[0].tick, 1);
    assert_eq!(plan.frames[1].tick, 2);
    assert_eq!(plan.total_ms, 1000, "velocidade 2x reduz hold pela metade");
    assert_eq!(plan.frames[0].pixels, Some(vec![7]));
    assert!(plan.gaps.iter().any(|g| g.contains("ausente")));
    // Retenção incompleta: captura sem pixels fica indisponível explícita.
    let mut incomplete = pkg.clone();
    incomplete.captures[0].pixels.clear();
    let plan = playback_plan(&incomplete, 1.0, 500, |_| true).unwrap();
    assert!(plan.frames[0].pixels.is_none());
    assert!(
        plan.frames[0]
            .unavailable_reason
            .as_deref()
            .unwrap()
            .contains("indisponível")
    );
    assert_eq!(
        playback_plan(&pkg, 0.0, 500, |_| true).unwrap_err().code,
        "E163"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn dashboard_render_is_visual_and_saves_png_without_touching_game() {
    let theme = Theme::default();
    let mut view = LiveView::new(theme.clone(), false).with_sound(true);
    view.set_context("fase 8", "code/assets", 10);
    let empty = render::render_dashboard(&view, 640, 360);
    view.on_observation(&ev(0, 1, "check_ok"));
    view.on_observation(&ev(1, 2, "check_fail"));
    let pixels = render::render_dashboard(&view, 640, 360);
    assert_eq!(pixels.len(), 640 * 360);
    assert_ne!(pixels, empty, "eventos mudam o dashboard");
    assert!(pixels.contains(&theme.ok));
    assert!(pixels.contains(&theme.error));
    let dir = scratch("dashboard");
    let out = dir.join("live.png");
    render::save_dashboard(&view, 320, 180, &out).unwrap();
    let (w, h, _) = gfx::read_rgb(&out).unwrap();
    assert_eq!((w, h), (320, 180));
    // Live desligado: barramento sem assinantes e sem processar eventos.
    let mut bus = EventBus::new(8);
    assert_eq!(bus.subscriber_count(), 0);
    assert!(!bus.has_subscribers());
    for i in 0..1000 {
        bus.publish("check_ok", "test", Value::i(i));
    }
    assert_eq!(bus.subscriber_count(), 0);
    assert_eq!(view.processed_events(), 2);
    std::fs::remove_dir_all(&dir).ok();
}
