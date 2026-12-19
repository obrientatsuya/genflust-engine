//! Phase 9 editor tool extension contracts (09-07): register/unload lifecycle,
//! fault containment, and a removable public-API data inspector used with the
//! reference project fixture.
mod scene_support;
use scene_support::*;

use api::{
    AssetSelection, EditorCommand, EditorContext, EditorPanel, EditorPanelRow, EditorTool,
    EngineError, Value,
};
use editor_core::{EditorToolHost, SceneDataInspector, SceneDoc};

struct BrokenTool;

impl EditorTool for BrokenTool {
    fn id(&self) -> &str {
        "broken"
    }
    fn commands(&self) -> Vec<EditorCommand> {
        vec![EditorCommand {
            id: "boom".into(),
            label: "Boom".into(),
            shortcut: None,
        }]
    }
    fn panel(&self, _context: &EditorContext) -> EditorPanel {
        EditorPanel {
            id: "broken".into(),
            title: "Broken".into(),
            rows: vec![EditorPanelRow {
                label: "state".into(),
                value: "ok".into(),
                role: "ok",
            }],
        }
    }
    fn assets(&self, _query: &str) -> Vec<AssetSelection> {
        Vec::new()
    }
    fn run(&mut self, _command: &str, _args: &Value) -> Result<Value, EngineError> {
        Err(EngineError::new(
            "E144",
            "tool exploded",
            "fix the extension command",
        ))
    }
}

#[test]
fn editor_tool_host_lifecycle_fault_containment_and_public_data_inspector() {
    let dir = project("tools");
    let context = EditorContext {
        scene: "scenes/main.toml".into(),
        selected_entity: Some("enemy1".into()),
        revision: "rev".into(),
    };
    let mut host = EditorToolHost::new();
    host.register(Box::new(SceneDataInspector::new(&dir)))
        .unwrap();
    host.register(Box::new(BrokenTool)).unwrap();
    assert_eq!(host.tool_ids(), vec!["scene_data", "broken"]);
    let commands = host.commands();
    assert!(
        commands
            .iter()
            .any(|(tool, c)| tool == "scene_data" && c.id == "refresh")
    );
    assert!(
        commands
            .iter()
            .any(|(tool, c)| tool == "broken" && c.id == "boom")
    );

    let panel = host.panel("scene_data", &context).unwrap();
    assert_eq!(panel.title, "Game data");
    assert!(
        panel
            .rows
            .iter()
            .any(|row| row.label == "entities" && row.value == "6")
    );
    assert!(
        panel
            .rows
            .iter()
            .any(|row| row.label == "selected.enemy1" && row.value.contains("sprite"))
    );
    let assets = host.assets("enemy");
    assert!(
        assets
            .iter()
            .any(|asset| asset.name == "enemy_idle" && asset.kind == "sprite")
    );

    let refreshed = host
        .run("scene_data", "refresh", &Value::map(Vec::new()))
        .unwrap();
    assert!(format!("{succeeded:?}", succeeded = refreshed).contains("scenes/main.toml"));
    let entity = host
        .run(
            "scene_data",
            "inspect_entity",
            &Value::map(vec![("entity".into(), Value::s("enemy1"))]),
        )
        .unwrap();
    assert!(format!("{entity:?}").contains("sprite"));

    // A failing tool is disabled with a diagnostic; the host keeps serving the
    // healthy tool and the project stays untouched/valid.
    let before = std::fs::read_to_string(dir.join("scenes/main.toml")).unwrap();
    let err = host
        .run("broken", "boom", &Value::map(Vec::new()))
        .unwrap_err();
    assert_eq!(err.code, "E144");
    assert_eq!(host.tool_ids(), vec!["scene_data"]);
    assert!(host.diagnostics()[0].contains("disabled after failure in 'boom'"));
    assert!(host.disabled().iter().any(|(id, _)| id == "broken"));
    assert!(host.run("broken", "boom", &Value::map(Vec::new())).is_err());

    // Lifecycle unload removes commands/panels/assets; the project still opens
    // and validates without the extension.
    assert!(host.unload("scene_data"));
    assert!(!host.unload("scene_data"));
    assert!(host.commands().is_empty());
    assert!(host.panel("scene_data", &context).is_none());
    let doc = SceneDoc::open(&dir).unwrap().unwrap();
    let mut scene: core::Scene = toml::from_str(&doc.rendered_text().unwrap()).unwrap();
    scene.resolve_presets().unwrap();
    scene.validate().unwrap();
    assert_eq!(
        before,
        std::fs::read_to_string(dir.join("scenes/main.toml")).unwrap()
    );
    std::fs::remove_dir_all(&dir).ok();
}
