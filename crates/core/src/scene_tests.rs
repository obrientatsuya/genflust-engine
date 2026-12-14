//! Testes de cena/preset separados para manter o módulo principal pequeno.

use std::path::Path;

use ecs::World;

use super::Scene;

const SCENE: &str = r#"
schema = 1
name = "demo"

[[entities]]
key = "player"
preset = "player"
[entities.components.transform]
x = 48
y = 120
[entities.components.sprite]
asset = "player_idle"
"#;

#[test]
fn loads_and_mounts_with_preset() {
    let mut scene: Scene = toml::from_str(SCENE).unwrap();
    scene.resolve_presets().unwrap();
    let mut w = World::new();
    scene.mount(&mut w, Path::new("scene.toml")).unwrap();
    let e = w.resolve("player").unwrap();
    assert_eq!(w.transform(e).unwrap().x, fx(48.0));
    assert_eq!(w.sprite(e).unwrap().asset, "player_idle");
    assert!(w.controller(e).is_some());
    assert_eq!(w.by_tag("player").len(), 1);
}

#[test]
fn mounts_all_scene_tags() {
    let scene: Scene =
        toml::from_str("schema = 1\n[[entities]]\nkey = \"both\"\ntags = [\"alpha\", \"beta\"]\n")
            .unwrap();
    let mut w = World::new();
    scene.mount(&mut w, Path::new("scene.toml")).unwrap();
    assert_eq!(w.by_tag("alpha").len(), 1);
    assert_eq!(w.by_tag("beta").len(), 1, "tags não podem ser descartadas");
}

#[test]
fn sprite_without_transform_fails_load() {
    let scene: Scene = toml::from_str(
        r#"
schema = 1
[[entities]]
key = "s"
[entities.components.sprite]
asset = "x"
"#,
    )
    .unwrap();
    let mut w = World::new();
    assert!(scene.mount(&mut w, Path::new("scene.toml")).is_err());
}

#[test]
fn unknown_preset_is_an_error() {
    let mut scene: Scene =
        toml::from_str("schema = 1\n[[entities]]\nkey = \"x\"\npreset = \"nope\"\n").unwrap();
    let err = scene.resolve_presets().unwrap_err();
    assert_eq!(err.code, "E033");
}

#[test]
fn duplicate_key_rejected_before_mutation() {
    let scene: Scene = toml::from_str(
        r#"
schema = 1
[[entities]]
key = "a"
[[entities]]
key = "a"
"#,
    )
    .unwrap();
    let err = scene.validate().unwrap_err();
    assert_eq!(err.code, "E014");
    let w = World::new();
    assert_eq!(w.active().len(), 0);
}

fn fx(v: f32) -> math::Fixed {
    math::Fixed::from_f32(v).unwrap()
}
