//! Phase 11 (ENG-11-07) isolated prototypes for candidate data editors.
//! Production schemas/runtime are untouched; TOML stays the source of truth.
use std::collections::BTreeSet;
use std::path::Path;

use editor_core::TileMapSession;
use serde::{Deserialize, Serialize};

fn tilemap_project() -> std::path::PathBuf {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/tileset");
    let dst = std::env::temp_dir().join(format!(
        "genflust-p11-editor-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    for rel in [
        "assets/tiles.png",
        "assets/tiles.toml",
        "maps/level.toml",
        "engine.toml",
    ] {
        let to = dst.join(rel);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(src.join(rel), to).unwrap();
    }
    dst
}

#[test]
fn tilemap_candidate_reuses_existing_session_validator_and_toml_save() {
    let dir = tilemap_project();
    let mut session = TileMapSession::open(&dir, "level").unwrap();
    let before = std::fs::read_to_string(dir.join("maps/level.toml")).unwrap();
    session.paint_cell(0, 0, 1).unwrap();
    session.save().unwrap();
    let saved = std::fs::read_to_string(dir.join("maps/level.toml")).unwrap();
    assert_ne!(before, saved);
    let reopened = TileMapSession::open(&dir, "level").unwrap();
    assert_eq!(reopened.map.tiles[0], 1);
    let parsed = assets::load_tilemap(&dir.join("maps/level.toml")).unwrap();
    assert_eq!(parsed.tiles[0], 1);
    // Shared validator rejects out-of-range tiles before save.
    let mut bad = reopened;
    assert_eq!(bad.paint_cell(0, 0, 999).unwrap_err().code, "E153");
    assert!(
        !assets::render_tilemap(&parsed).unwrap().is_empty(),
        "same canonical TOML renderer is shared with runtime"
    );
    std::fs::remove_dir_all(dir).ok();
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct ProtoDialog {
    schema: u32,
    #[serde(default)]
    node: Vec<ProtoNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct ProtoNode {
    id: String,
    text: String,
    #[serde(default)]
    next: Option<String>,
    #[serde(default)]
    choice: Vec<ProtoChoice>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct ProtoChoice {
    label: String,
    to: String,
}

impl ProtoDialog {
    fn validate(&self) -> Result<(), String> {
        if self.schema != 1 {
            return Err("schema must be 1".into());
        }
        let mut ids = BTreeSet::new();
        for node in &self.node {
            if !ids.insert(node.id.as_str()) {
                return Err(format!("duplicate node id: {}", node.id));
            }
        }
        for node in &self.node {
            if let Some(next) = &node.next
                && !ids.contains(next.as_str())
            {
                return Err(format!("dangling next: {next}"));
            }
            for c in &node.choice {
                if !ids.contains(c.to.as_str()) {
                    return Err(format!("dangling choice target: {}", c.to));
                }
            }
        }
        Ok(())
    }
    fn interaction_set_text(&mut self, id: &str, text: &str) -> Result<(), String> {
        let node = self
            .node
            .iter_mut()
            .find(|n| n.id == id)
            .ok_or_else(|| format!("missing node: {id}"))?;
        node.text = text.to_string();
        self.validate()
    }
}

#[test]
fn dialog_candidate_prototype_is_roundtrip_toml_with_shared_style_validation() {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p11-dialog-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let initial = ProtoDialog {
        schema: 1,
        node: vec![
            ProtoNode {
                id: "greet".into(),
                text: "Hello traveler".into(),
                next: Some("bye".into()),
                choice: vec![ProtoChoice {
                    label: "Bye".into(),
                    to: "bye".into(),
                }],
            },
            ProtoNode {
                id: "bye".into(),
                text: "Farewell".into(),
                next: None,
                choice: vec![],
            },
        ],
    };
    initial.validate().unwrap();
    let path = dir.join("dialogs/guide.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, toml::to_string(&initial).unwrap()).unwrap();
    let mut reopened: ProtoDialog =
        toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    reopened
        .interaction_set_text("greet", "Hello human")
        .unwrap();
    std::fs::write(&path, toml::to_string(&reopened).unwrap()).unwrap();
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("Hello human"));
    assert_eq!(toml::from_str::<ProtoDialog>(&saved).unwrap(), reopened);
    // A dangling target is rejected, not silently repaired.
    let mut broken = reopened.clone();
    broken.node[0].next = Some("missing".into());
    assert!(broken.validate().is_err());
    // Cost signal: prototype needed its own struct/validator because no
    // shared dialog schema exists in production yet.
    let dialog_kit = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kits/gameplay/controllers/dialog.luau"),
    )
    .unwrap();
    assert!(dialog_kit.contains("dialog_next"));
    std::fs::remove_dir_all(dir).ok();
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct ProtoMachine {
    schema: u32,
    state: Vec<String>,
    #[serde(default)]
    transition: Vec<ProtoTransition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct ProtoTransition {
    from: String,
    trigger: String,
    to: String,
}

impl ProtoMachine {
    fn validate(&self) -> Result<(), String> {
        if self.schema != 1 || self.state.is_empty() {
            return Err("schema = 1 and at least one state required".into());
        }
        let states: BTreeSet<&str> = self.state.iter().map(String::as_str).collect();
        if states.len() != self.state.len() {
            return Err("duplicate state".into());
        }
        let mut seen = BTreeSet::new();
        for t in &self.transition {
            if !states.contains(t.from.as_str()) || !states.contains(t.to.as_str()) {
                return Err(format!("transition references missing state: {t:?}"));
            }
            if t.trigger.trim().is_empty() || !seen.insert((t.from.as_str(), t.trigger.as_str())) {
                return Err(format!("empty or duplicate trigger: {t:?}"));
            }
        }
        Ok(())
    }
    fn step(&self, state: &str, trigger: &str) -> Option<&str> {
        self.transition
            .iter()
            .find(|t| t.from == state && t.trigger == trigger)
            .map(|t| t.to.as_str())
    }
}

#[test]
fn state_machine_candidate_prototype_edit_save_simulate_and_compare_luau() {
    let machine = ProtoMachine {
        schema: 1,
        state: vec!["closed".into(), "open".into()],
        transition: vec![
            ProtoTransition {
                from: "closed".into(),
                trigger: "dialog_open".into(),
                to: "open".into(),
            },
            ProtoTransition {
                from: "open".into(),
                trigger: "dialog_close".into(),
                to: "closed".into(),
            },
        ],
    };
    machine.validate().unwrap();
    let mut edited = machine.clone();
    edited.transition.push(ProtoTransition {
        from: "open".into(),
        trigger: "dialog_next".into(),
        to: "open".into(),
    });
    let text = toml::to_string(&edited).unwrap();
    let parsed: ProtoMachine = toml::from_str(&text).unwrap();
    parsed.validate().unwrap();
    assert_eq!(parsed.step("open", "dialog_next"), Some("open"));
    assert_eq!(parsed.step("open", "dialog_close"), Some("closed"));
    let mut bad = parsed.clone();
    bad.transition[0].trigger = "dialog_open".into();
    bad.transition.push(ProtoTransition {
        from: "closed".into(),
        trigger: "dialog_open".into(),
        to: "open".into(),
    });
    assert!(
        bad.validate().is_err(),
        "duplicate trigger must be rejected"
    );

    // Existing 31-line Luau controller already handles this machine and keeps
    // state in scalar props; a new TOML language would add schema/runtime code.
    let luau = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kits/gameplay/controllers/dialog.luau"),
    )
    .unwrap();
    assert!(luau.lines().count() <= 40);
    assert!(luau.contains("ent.set(e, \"dialog_open\", 1)"));
}
