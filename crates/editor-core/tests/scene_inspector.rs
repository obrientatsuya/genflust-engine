//! Phase 9 scene inspector (09-02/09-03): schema field parity, component
//! dependencies, controller/state, override origins, relations and messages.
mod scene_support;
use scene_support::*;

use std::collections::BTreeMap;

use editor_core::{FieldOrigin, SceneDoc};
#[test]
fn schema_parity_components_controller_and_override_origins() {
    let dir = project("schema");
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    let before = doc.rendered_text().unwrap();
    let err = doc
        .set_field("enemy1", "collider", "w", "99999")
        .unwrap_err();
    assert_eq!(err.code, "E039");
    let bad: toml::Value = toml::from_str(
        "schema = 1\n[[entities]]\nkey = \"enemy1\"\npreset = \"enemy\"\n[entities.components.transform]\nx = 0\ny = 0\n[entities.components.collider]\nw = 99999\nh = 12\n",
    )
    .unwrap();
    let check = schema::scene_check::schema_errors("scenes/main.toml", &bad);
    assert_eq!(
        (err.code, err.msg.as_str(), err.fix.as_str()),
        (check[0].code, check[0].msg.as_str(), check[0].fix.as_str())
    );
    assert_eq!(
        before,
        doc.rendered_text().unwrap(),
        "rejected edit reverts"
    );

    doc.add_component("door", "sprite").unwrap();
    let blocked = doc.remove_component("door", "transform").unwrap_err();
    assert_eq!(blocked.code, "E013");
    assert!(blocked.msg.contains("sprite"), "{}", blocked.msg);
    let after = doc.rendered_text().unwrap();
    assert_eq!(after, doc.rendered_text().unwrap());
    let removed = doc.remove_component_cascade("door", "transform").unwrap();
    assert!(removed.contains(&"sprite".to_string()) && removed.contains(&"transform".to_string()));
    assert!(doc.entity("door").unwrap().components.is_empty());
    let unchanged = doc.rendered_text().unwrap();
    let missing = doc
        .set_controller("door", "missing_ctrl", vec![], BTreeMap::new())
        .unwrap_err();
    assert_eq!(missing.code, "E035");
    assert_eq!(unchanged, doc.rendered_text().unwrap());
    write(&dir, "controllers/hello.luau", "local M = {}\nreturn M\n");
    doc.set_controller(
        "door",
        "hello",
        vec!["ping".into()],
        BTreeMap::from([("hp".to_string(), core::PropValue::Int(3))]),
    )
    .unwrap();
    let ctrl = doc
        .entity("door")
        .unwrap()
        .components
        .into_iter()
        .find(|c| c.name == "controller")
        .unwrap();
    assert!(
        ctrl.fields
            .iter()
            .any(|f| f.name == "module" && f.value == "hello")
    );
    assert!(ctrl.fields.iter().any(|f| f.name == "hp" && f.value == "3"));
    let bad_state = doc
        .set_field("door", "controller", "nested", "[1,2]")
        .unwrap_err();
    assert_eq!(bad_state.code, "E153");

    let speed = doc
        .entity("enemy1")
        .unwrap()
        .components
        .into_iter()
        .find(|c| c.name == "props")
        .unwrap()
        .fields
        .into_iter()
        .find(|f| f.name == "speed")
        .unwrap();
    assert_eq!(speed.origin, FieldOrigin::Explicit);
    let alive = doc
        .entity("enemy1")
        .unwrap()
        .components
        .into_iter()
        .find(|c| c.name == "props")
        .unwrap()
        .fields
        .into_iter()
        .find(|f| f.name == "alive")
        .unwrap();
    assert_eq!(alive.origin, FieldOrigin::Preset);
    doc.restore_default("enemy1", "props", "speed").unwrap();
    let saved = doc.rendered_text().unwrap();
    assert!(!saved.contains("speed = 3"), "{saved}");
    doc.set_field("enemy1", "sprite", "asset", "slime").unwrap();
    let raw_text = doc.rendered_text().unwrap();
    assert!(raw_text.contains("[entities.components.sprite]"));
    assert!(
        !raw_text.contains("flipx"),
        "no redundant default overrides: {raw_text}"
    );
    doc.restore_default("enemy1", "sprite", "asset").unwrap();
    assert!(
        !doc.rendered_text()
            .unwrap()
            .contains("[entities.components.sprite]")
    );
    doc.save().unwrap();
    let reopen = SceneDoc::open(&dir).unwrap().unwrap();
    assert_eq!(
        reopen
            .entity("enemy1")
            .unwrap()
            .components
            .iter()
            .find(|c| c.name == "sprite")
            .unwrap()
            .fields[0]
            .origin,
        FieldOrigin::Preset
    );
}

#[test]
fn relations_references_messages_and_diagnostics() {
    let dir = project("relations");
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    let before = doc.rendered_text().unwrap();
    let preview = doc
        .preview_parent("door", Some("player"), Some("hand"), true, Some("destroy"))
        .unwrap();
    assert!(preview.summary.contains("destroy"));
    assert_eq!(before, doc.rendered_text().unwrap());
    doc.set_parent("door", Some("player"), Some("hand"), true, Some("destroy"))
        .unwrap();
    let view = doc.entity("door").unwrap();
    assert_eq!(view.parent.as_deref(), Some("player"));
    assert_eq!(view.socket.as_deref(), Some("hand"));
    assert_eq!(view.remove_policy.as_deref(), Some("destroy"));
    let with_parent = doc.rendered_text().unwrap();
    let cycle = doc
        .set_parent("player", Some("door"), None, false, None)
        .unwrap_err();
    assert_eq!(cycle.code, "E017");
    assert_eq!(
        with_parent,
        doc.rendered_text().unwrap(),
        "cycle leaves document unchanged"
    );
    let missing = doc
        .set_parent("door", Some("player"), Some("nope"), false, None)
        .unwrap_err();
    assert_eq!(missing.code, "E018");
    assert_eq!(with_parent, doc.rendered_text().unwrap());
    doc.detach("door").unwrap();
    assert!(doc.entity("door").unwrap().parent.is_none());

    let transform_before = doc.entity("door").unwrap().components[0].fields.clone();
    doc.set_reference("door", "owner", Some("player")).unwrap();
    assert_eq!(
        doc.entity("door").unwrap().references.get("owner").unwrap(),
        "player"
    );
    assert!(doc.entity("door").unwrap().parent.is_none());
    assert_eq!(
        transform_before,
        doc.entity("door").unwrap().components[0].fields,
        "logical ref never moves/attaches"
    );
    let mut scene: core::Scene = toml::from_str(&doc.rendered_text().unwrap()).unwrap();
    scene.resolve_presets().unwrap();
    let mut world = ecs::World::new();
    scene
        .mount(&mut world, &dir.join("scenes/main.toml"))
        .unwrap();
    let door = world.resolve("door").unwrap();
    assert!(world.parent_of(door).is_none());
    assert_eq!(
        doc.set_reference("door", "owner", Some("ghost"))
            .unwrap_err()
            .code,
        "E038"
    );
    assert_eq!(
        doc.set_reference("door", "bogus", Some("player"))
            .unwrap_err()
            .code,
        "E038"
    );

    doc.add_message(
        "relay",
        "open",
        "door",
        BTreeMap::from([("key".into(), toml::Value::String("gold".into()))]),
    )
    .unwrap();
    assert_eq!(doc.entity("relay").unwrap().messages[0].target, "door");
    assert_eq!(
        doc.add_message("relay", "open", "ghost", BTreeMap::new())
            .unwrap_err()
            .code,
        "E019"
    );
    let mut big = BTreeMap::new();
    let mut core_payload = BTreeMap::new();
    for i in 0..17 {
        big.insert(format!("k{i}"), toml::Value::Integer(i));
        core_payload.insert(format!("k{i}"), core::PropValue::Int(i));
    }
    let contract = core::validate_message("open", &core_payload).unwrap_err();
    let editor_err = doc.add_message("relay", "open", "door", big).unwrap_err();
    assert_eq!(
        (
            editor_err.code,
            editor_err.msg.as_str(),
            editor_err.fix.as_str()
        ),
        (contract.code, contract.msg.as_str(), contract.fix.as_str())
    );

    // Causal diagnostics point only at real fields/entities.
    let err = api::EngineError::new(
        "E035",
        "cena scenes/main.toml: entidade relay: controller inexistente: relay",
        "crie controllers/relay.luau",
    );
    let pointers = doc.locate_error(&err);
    assert_eq!(pointers.len(), 1);
    assert_eq!(pointers[0].entity, "relay");
    assert_eq!(pointers[0].component.as_deref(), Some("controller"));
    assert_eq!(pointers[0].field.as_deref(), Some("module"));
    let unrelated = api::EngineError::new("E144", "disco cheio", "libere espaço");
    assert!(doc.locate_error(&unrelated).is_empty());
    let ghost = api::EngineError::new("E035", "entidade ghost: controller inexistente", "crie");
    assert!(doc.locate_error(&ghost).is_empty());
}
