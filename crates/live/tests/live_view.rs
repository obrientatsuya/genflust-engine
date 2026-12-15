//! Contrato do Live View MVP: cores semânticas fixas, efeitos ≤400ms,
//! `--calm`, temas TOML e moldura que nunca cobre a área do jogo.

use api::Value;
use events::{Event, EventBus};
use gfx::Framebuffer;
use live::{LiveView, MAX_EFFECT_MS, MAX_FEED, Theme};

fn event(kind: &str, seq: u64, payload: Value) -> Event {
    Event {
        kind: kind.into(),
        tick: 1,
        origin: "engine".into(),
        sequence: seq,
        payload,
    }
}

#[test]
fn events_map_to_fixed_semantic_colors_and_short_effects() {
    let theme = Theme::builtin("default").unwrap();
    let mut view = LiveView::new(theme.clone(), false);
    let mut bus = EventBus::new(32);
    let sub = bus.subscribe();
    bus.publish(
        "check_ok",
        "engine",
        Value::map(vec![("missing".into(), Value::i(0))]),
    );
    bus.publish(
        "check_fail",
        "engine",
        Value::map(vec![("errors".into(), Value::i(1))]),
    );
    bus.publish("file_changed", "watcher", Value::s("main.luau"));
    bus.publish("reload", "engine", Value::s("ok"));
    for event in bus.drain(sub) {
        assert!(view.on_event(&event));
    }
    let roles: Vec<&str> = view.feed().iter().map(|f| f.role).collect();
    assert_eq!(roles, ["ok", "error", "change", "new"]);
    let colors: Vec<u8> = view.feed().iter().map(|f| f.color).collect();
    assert_eq!(colors, [theme.ok, theme.error, theme.change, theme.new]);
    assert!(
        view.effects()
            .iter()
            .all(|e| e.duration_ms <= MAX_EFFECT_MS)
    );
    assert!(view.on_event(&event("state_changed", 99, Value::s("x"))));
    assert!(!view.on_event(&event("unknown_noise", 100, Value::s("x"))));
    view.tick_ms(MAX_EFFECT_MS);
    assert!(view.effects().is_empty());
    assert_eq!(view.border_color(), None);
}

#[test]
fn feed_is_bounded_and_border_never_covers_game_area() {
    let mut view = LiveView::new(Theme::builtin("neon").unwrap(), false);
    for i in 0..(MAX_FEED as u64 + 5) {
        view.on_event(&event("entity_spawned", i, Value::s("e")));
    }
    assert_eq!(view.feed().len(), MAX_FEED);
    assert_eq!(view.feed().front().unwrap().sequence, 5);

    let mut fb = Framebuffer::new();
    fb.clear(3);
    view.paint_border(&mut fb);
    let border = view.border_color().unwrap();
    assert_eq!(fb.get(0, 0), border);
    assert_eq!(fb.get(319, 179), border);
    assert_eq!(fb.get(160, 90), 3, "interior do jogo intacto");
    for y in 1..179 {
        for x in 1..319 {
            assert_eq!(fb.get(x, y), 3);
        }
    }
}

#[test]
fn calm_reduces_motion_and_duration_and_themes_validate() {
    let mut calm = LiveView::new(Theme::builtin("default").unwrap(), true);
    calm.on_event(&event("check_fail", 1, Value::s("erro")));
    let effect = &calm.effects()[0];
    assert!(!effect.shake);
    assert!(effect.duration_ms <= 160);
    let mut normal = LiveView::new(Theme::builtin("default").unwrap(), false);
    normal.on_event(&event("check_fail", 1, Value::s("erro")));
    assert!(normal.effects()[0].shake);
    assert!(normal.effects()[0].duration_ms <= MAX_EFFECT_MS);

    let neon = Theme::builtin("neon").unwrap();
    let high = Theme::builtin("high_contrast").unwrap();
    assert_ne!(neon.frame, high.frame);
    assert_eq!(neon.ok, high.ok, "cores semânticas fixas entre temas");
    let bad = Theme {
        name: "bad".into(),
        ok: 99,
        ..Theme::default()
    };
    assert_eq!(bad.validate().unwrap_err().code, "E145");
    assert_eq!(
        Theme::resolve(&std::env::temp_dir(), "missing_theme")
            .unwrap_err()
            .code,
        "E145"
    );
}
