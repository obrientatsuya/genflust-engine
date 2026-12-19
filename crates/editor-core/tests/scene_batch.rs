//! Phase 9 persistence safety (09-04): atomic batches at the boundary, concrete
//! runtime->TOML diffs, transient/handle rejection, history/roundtrip and
//! external conflict reconciliation.
use std::path::{Path, PathBuf};

use editor_core::{ConflictPolicy, RuntimeValue, SceneDoc, SceneOp};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p9b-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, rel: &str, body: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
}

fn project(name: &str) -> PathBuf {
    let dir = scratch(name);
    write(
        &dir,
        "engine.toml",
        "name = \"p9b\"\nscene = \"scenes/main.toml\"\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        r#"# roundtrip comment
schema = 1
name = "main"

[[entities]]
key = "player"
tags = ["player"]
[entities.components.transform]
x = 48
y = 120

[[entities]]
key = "enemy1"
[entities.components.transform]
x = 83
y = 136
[entities.components.props]
speed = 3
"#,
    );
    dir
}

#[test]
fn batch_preview_apply_and_history_are_atomic() {
    let dir = project("batch");
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    let before = doc.rendered_text().unwrap();
    let ops = vec![
        SceneOp::SetField {
            key: "enemy1".into(),
            comp: "props".into(),
            field: "speed".into(),
            value: "5".into(),
        },
        SceneOp::SetTransform {
            key: "player".into(),
            x: 60.0,
            y: 70.0,
        },
    ];
    let preview = doc.preview_batch(&ops).unwrap();
    assert_eq!(
        before,
        doc.rendered_text().unwrap(),
        "preview never mutates"
    );
    assert_eq!(
        preview.candidate.entity("enemy1").unwrap().components[1].fields[0].value,
        "5"
    );
    let hydrate = preview
        .diff
        .iter()
        .find(|d| d.entity == "enemy1" && d.component == "props")
        .unwrap();
    assert_eq!(
        (hydrate.old.as_deref(), hydrate.new.as_deref()),
        (Some("3"), Some("5"))
    );
    assert!(
        preview
            .diff
            .iter()
            .any(|d| d.entity == "player" && d.field == "x" && d.new.as_deref() == Some("60"))
    );

    let bad = vec![
        ops[0].clone(),
        SceneOp::SetField {
            key: "enemy1".into(),
            comp: "transform".into(),
            field: "x".into(),
            value: "not-a-number".into(),
        },
    ];
    assert!(doc.preview_batch(&bad).is_err());
    assert!(doc.apply_batch(&bad).is_err());
    assert_eq!(
        before,
        doc.rendered_text().unwrap(),
        "invalid batch is atomic"
    );

    let diff = doc.apply_batch(&ops).unwrap();
    assert!(diff.len() >= 3);
    assert!(doc.can_undo());
    assert_eq!(doc.history_depth(), 1);
    let applied = doc.rendered_text().unwrap();
    assert!(doc.undo());
    assert_eq!(before, doc.rendered_text().unwrap());
    assert!(doc.can_redo());
    assert!(doc.redo());
    assert_eq!(applied, doc.rendered_text().unwrap());
}

#[test]
fn persist_plan_shows_concrete_diff_and_rejects_transient_handles() {
    let dir = project("persist");
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    let values = vec![
        RuntimeValue {
            entity: "player".into(),
            component: "transform".into(),
            field: "x".into(),
            value: "60".into(),
        },
        RuntimeValue {
            entity: "enemy1".into(),
            component: "props".into(),
            field: "speed".into(),
            value: "4".into(),
        },
        RuntimeValue {
            entity: "enemy1".into(),
            component: "reference".into(),
            field: "owner".into(),
            value: "player".into(),
        },
    ];
    let plan = doc.plan_persist(&values).unwrap();
    assert_eq!(plan.len(), 3);
    assert_eq!(
        (plan[0].old.as_deref(), plan[0].new.as_str()),
        (Some("48"), "60")
    );
    assert_eq!(
        (plan[1].old.as_deref(), plan[1].new.as_str()),
        (Some("3"), "4")
    );

    let before = doc.rendered_text().unwrap();
    let diff = doc.apply_persist(&plan, &[0]).unwrap();
    assert_eq!(diff.len(), 1);
    assert_eq!(diff[0].entity, "player");
    assert_eq!(
        doc.entity("enemy1").unwrap().components[1].fields[0].value,
        "3"
    );
    assert!(doc.entity("player").unwrap().components[0].fields[0].value == "60");
    assert_eq!(doc.apply_persist(&plan, &[2]).unwrap().len(), 1);
    assert_eq!(
        doc.entity("enemy1")
            .unwrap()
            .references
            .get("owner")
            .unwrap(),
        "player"
    );

    let transient = RuntimeValue {
        entity: "player".into(),
        component: "runtime".into(),
        field: "handle".into(),
        value: "1".into(),
    };
    assert!(doc.plan_persist(&[transient]).is_err());
    let handle_ref = RuntimeValue {
        entity: "enemy1".into(),
        component: "reference".into(),
        field: "owner".into(),
        value: "4294967297".into(),
    };
    assert!(doc.plan_persist(&[handle_ref]).is_err());
    let ghost = RuntimeValue {
        entity: "ghost".into(),
        component: "transform".into(),
        field: "x".into(),
        value: "1".into(),
    };
    assert!(doc.plan_persist(&[ghost]).is_err());
    let saved = doc.rendered_text().unwrap();
    assert!(!saved.contains("handle") && saved.contains("\"player\""));
    assert_ne!(before, saved);
}

#[test]
fn conflict_reconcile_history_and_comment_roundtrip() {
    let dir = project("conflict");
    let mut doc = SceneDoc::open(&dir).unwrap().unwrap();
    let path = dir.join("scenes/main.toml");
    let original = std::fs::read_to_string(&path).unwrap();
    doc.set_field("enemy1", "props", "speed", "4").unwrap();
    assert!(doc.is_dirty());
    assert!(doc.undo(), "history undo");
    assert!(!doc.is_dirty());
    doc.save().unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        original,
        "undo-to-original save is a byte-preserving no-op with comments"
    );
    assert!(doc.redo());

    // External CLI/agent edit while the editor is stale.
    let external = original.replace("speed = 3", "speed = 7");
    std::fs::write(&path, &external).unwrap();
    let err = doc.save().unwrap_err();
    assert_eq!(err.code, "E154");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        external,
        "stale save never erases external edit"
    );
    assert_eq!(
        doc.entity("enemy1").unwrap().components[1].fields[0].value,
        "4"
    );

    // Explicit reconcile: reload takes disk; invalid disk keeps current doc.
    assert!(doc.reload().unwrap());
    assert_eq!(
        doc.entity("enemy1").unwrap().components[1].fields[0].value,
        "7"
    );
    std::fs::write(
        &path,
        "schema = 1\n[[entities]]\nkey = \"x\"\n[entities.components.transform]\nx = \"bad\"\n",
    )
    .unwrap();
    let err = doc.reload().unwrap_err();
    assert_eq!(err.code, "E039");
    assert_eq!(
        doc.entity("enemy1").unwrap().components[1].fields[0].value,
        "7"
    );

    // Explicit overwrite is allowed and writes stable TOML.
    doc.set_field("enemy1", "props", "speed", "9").unwrap();
    doc.save_with(ConflictPolicy::Overwrite).unwrap();
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("speed = 9"));
    assert!(saved.contains("key = \"player\""));
    doc.save().unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        saved,
        "stable second save"
    );
    assert!(!doc.reload().unwrap(), "same revision is a no-op");
}
