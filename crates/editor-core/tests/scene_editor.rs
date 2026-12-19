//! Phase 9 scene editor core (09-01): lifecycle, reload diagnostics,
//! outliner/search, editor-only markers, preset insertion and positioning.
mod scene_support;
use editor_core::SceneDoc;
use scene_support::*;
#[test]
fn lifecycle_create_validate_reload_and_noop_save() {
    let dir = project("lifecycle");
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    let path = dir.join("scenes/main.toml");
    let original = std::fs::read_to_string(&path).unwrap();
    doc.save().unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        original,
        "no-op save preserves bytes and comments"
    );
    // Invalid external edit never replaces the valid document.
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"a\"\n[[entities]]\nkey = \"a\"\n",
    );
    let err = doc.reload().unwrap_err();
    assert_eq!(err.code, "E014");
    assert!(doc.entity("player").is_some());
    // Creating a scene validates the TOML with the same core loader.
    let created = SceneDoc::create_named(&dir, "arena").unwrap();
    assert!(dir.join("scenes/arena.toml").is_file());
    let mut scene: core::Scene = toml::from_str(&created.rendered_text().unwrap()).unwrap();
    scene.resolve_presets().unwrap();
    scene.validate().unwrap();
    assert!(SceneDoc::create_named(&dir, "arena").is_err());
    // Invalid explicit field is rejected at open with the shared diagnostic.
    write(
        &dir,
        "scenes/bad.toml",
        "schema = 1\n[[entities]]\nkey = \"x\"\n[entities.components.transform]\nx = \"nope\"\ny = 0\n",
    );
    let err = SceneDoc::open_rel(&dir, "scenes/bad.toml").unwrap_err();
    assert_eq!(err.code, "E039");
}

#[test]
fn outliner_search_markers_presets_and_dependencies() {
    let dir = project("outliner");
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    assert_eq!(doc.search_entities("spawn")[0].key, "spawn_point");
    assert_eq!(doc.search_entities("PLAYER")[0].key, "player");
    let markers = doc.markers();
    assert!(
        markers
            .iter()
            .any(|m| m.key == "spawn_point" && m.kind == "spawn")
    );
    assert!(
        markers
            .iter()
            .any(|m| m.key == "radio" && m.kind == "audio")
    );
    assert!(
        markers
            .iter()
            .any(|m| m.key == "relay" && m.kind == "logic")
    );
    assert!(
        !markers.iter().any(|m| m.key == "player"),
        "sprite entity is not a marker"
    );
    let before = doc.rendered_text().unwrap();
    let _ = doc.markers();
    assert_eq!(
        before,
        doc.rendered_text().unwrap(),
        "markers are editor-only"
    );

    let relay_choices = doc.component_choices("relay");
    let sprite = relay_choices.iter().find(|c| c.name == "sprite").unwrap();
    assert!(!sprite.available && sprite.reason.as_deref().unwrap().contains("transform"));
    assert!(sprite.requires.contains(&"transform".to_string()));
    assert!(
        !sprite.fields.is_empty(),
        "fields come from schema registry"
    );

    doc.insert_entity("new_enemy", "enemy", Some((40.0, 80.0)))
        .unwrap();
    let raw = doc.doc_value().clone();
    let raw_entity = raw
        .get("entities")
        .and_then(|v| v.as_array())
        .unwrap()
        .iter()
        .find(|e| e.get("key").and_then(|v| v.as_str()) == Some("new_enemy"))
        .unwrap();
    let keys: Vec<&String> = raw_entity
        .get("components")
        .and_then(|v| v.as_table())
        .unwrap()
        .keys()
        .collect();
    assert_eq!(
        keys,
        vec![&"transform".to_string()],
        "only preset-declared transform is written"
    );
    let view = doc.entity("new_enemy").unwrap();
    assert!(
        view.components.iter().any(|c| c.name == "sprite"),
        "preset resolves sprite"
    );
    assert!(
        doc.insert_entity("marker2", "empty", Some((1.0, 2.0)))
            .is_err()
    );
    doc.insert_entity("marker2", "empty", None).unwrap();
    assert!(doc.entity("marker2").unwrap().components.is_empty());
    doc.set_transform("new_enemy", 50.0, 60.0).unwrap();
    let tr = doc
        .entity("new_enemy")
        .unwrap()
        .components
        .into_iter()
        .find(|c| c.name == "transform")
        .unwrap();
    assert_eq!(tr.fields[0].value, "50");
    assert_eq!(tr.fields[1].value, "60");
}
