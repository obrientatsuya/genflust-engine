use editor_core::SceneDoc;

fn scene_project() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-scene-doc-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    std::fs::create_dir_all(dir.join("controllers")).unwrap();
    std::fs::write(
        dir.join("controllers/enemy.luau"),
        "local M = {}\nreturn M\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("engine.toml"),
        "name = \"scene-test\"\nscene = \"scenes/level1.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("scenes/level1.toml"),
        r#"schema = 1
name = "level1"

[[entities]]
key = "enemy1"
preset = "enemy"
tags = ["enemy"]
[entities.components.transform]
x = 83
y = 136
[entities.components.props]
speed = 1
alive = 1
"#,
    )
    .unwrap();
    dir
}

#[test]
fn scene_doc_lists_entities_edits_attributes_and_adds_components() {
    let dir = scene_project();
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    assert_eq!(doc.rel_path(), "scenes/level1.toml");
    assert_eq!(doc.scene_name(), "level1");
    let entities = doc.entities();
    assert_eq!(entities.len(), 1);
    assert_eq!(entities[0].key, "enemy1");
    assert_eq!(entities[0].preset.as_deref(), Some("enemy"));
    assert!(entities[0].components.iter().any(|c| c.name == "props"));

    let msg = doc.set_field("enemy1", "props", "speed", "3").unwrap();
    assert!(msg.contains("speed = 3"), "{msg}");
    let speed = doc.entities()[0]
        .components
        .iter()
        .find(|c| c.name == "props")
        .and_then(|c| c.fields.iter().find(|f| f.name == "speed"))
        .map(|f| f.value.clone());
    assert_eq!(speed.as_deref(), Some("3"));

    let added = doc.add_component("enemy1", "collider").unwrap();
    assert_eq!(added, "added collider to enemy1");
    let view = &doc.entities()[0];
    let collider = view
        .components
        .iter()
        .find(|c| c.name == "collider")
        .unwrap();
    assert!(
        collider
            .fields
            .iter()
            .any(|f| f.name == "w" && f.value == "8")
    );
    doc.set_field("enemy1", "collider", "w", "14").unwrap();

    // Duplicate add fails cleanly without mutating.
    assert!(doc.add_component("enemy1", "collider").is_err());
    doc.save().unwrap();
    let saved = std::fs::read_to_string(dir.join("scenes/level1.toml")).unwrap();
    assert!(saved.contains("speed = 3"), "{saved}");
    assert!(saved.contains("[entities.components.collider]"), "{saved}");

    // Reopen and verify persistence.
    let again = SceneDoc::open(&dir).unwrap().unwrap();
    let entities = again.entities();
    assert!(entities[0].components.iter().any(|c| c.name == "collider"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn invalid_edit_is_rejected_and_reverted() {
    let dir = scene_project();
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    // Invalid type keeps old value.
    let err = doc
        .set_field("enemy1", "props", "speed", "fast")
        .unwrap_err();
    assert_eq!(err.code, "E153");
    let speed = doc.entities()[0]
        .components
        .iter()
        .find(|c| c.name == "props")
        .and_then(|c| c.fields.iter().find(|f| f.name == "speed"))
        .map(|f| f.value.clone());
    assert_eq!(speed.as_deref(), Some("1"));
    // Missing entity fails clearly.
    assert!(doc.set_field("ghost", "props", "speed", "2").is_err());
    assert!(doc.add_component("enemy1", "unknown").is_err());
    // Implicit main-only project has no SceneDoc.
    let empty =
        std::env::temp_dir().join(format!("genflust-scene-doc-empty-{}", std::process::id()));
    std::fs::create_dir_all(&empty).unwrap();
    std::fs::write(empty.join("engine.toml"), "name = \"empty\"\n").unwrap();
    assert!(SceneDoc::open(&empty).unwrap().is_none());
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&empty).ok();
}
