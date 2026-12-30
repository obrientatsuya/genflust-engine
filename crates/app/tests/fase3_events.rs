//! Eventos de gameplay por escopo, reentrância e limpeza na troca de cena.

use std::path::PathBuf;

use app::Project;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-events-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join("controllers")).unwrap();
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    std::fs::write(
        dir.join("engine.toml"),
        "name = \"events\"\nscene = \"scenes/main.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "function load() end\nfunction update(dt) end\nfunction draw() end\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("controllers/relay.luau"),
        r#"--!strict
local R = {}
function R.load(self, e)
  self.sent = false
  scene.set("loads", (scene.get("loads") or 0) + 1)
end
function R.update(self, e, dt)
  if not self.sent then
    self.sent = true
    evt.emit("ping", {})
  end
end
function R.on_event(self, e, origin, name, payload)
  local tag = ent.get(e, "tag") or "?"
  local key = tag .. "_" .. name
  scene.set(key, (scene.get(key) or 0) + 1)
  if name == "ping" then
    evt.emit("pong", {})
  end
end
function R.unload(self, e)
  scene.set("unloads", (scene.get("unloads") or 0) + 1)
end
return R
"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("scenes/main.toml"),
        r#"schema = 1
[[entities]]
key = "r1"
preset = "relay"
tags = ["r1"]
[entities.components.props]
tag = "r1"
[entities.controller]
module = "relay"
events = ["ping", "pong"]
"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("scenes/two.toml"),
        r#"schema = 1
[[entities]]
key = "r1"
preset = "relay"
tags = ["r1"]
[entities.components.props]
tag = "r1"
[entities.controller]
module = "relay"
events = ["ping", "pong"]

[[entities]]
key = "r2"
preset = "relay"
tags = ["r2"]
[entities.components.props]
tag = "r2"
[entities.controller]
module = "relay"
events = ["pong"]
"#,
    )
    .unwrap();
    dir
}

fn get(project: &Project, key: &str) -> Option<f64> {
    let world = project.world.lock().unwrap();
    world.session_get(key).and_then(|v| v.as_f64())
}

#[test]
fn events_are_ordered_and_cleaned_on_scene_change() {
    let dir = scratch("scope");
    let mut project = Project::build(&dir, 42).unwrap();
    project.run_frames(5).unwrap();
    assert_eq!(get(&project, "loads"), Some(1.0));
    assert_eq!(get(&project, "r1_ping"), Some(1.0), "ping entregue uma vez");
    assert_eq!(get(&project, "r1_pong"), Some(1.0), "pong no tick seguinte");
    assert_eq!(get(&project, "unloads"), None);

    project.load_scene("main").unwrap();
    project.run_frames(3).unwrap();
    assert_eq!(get(&project, "unloads"), Some(1.0), "unload na troca");
    assert_eq!(get(&project, "loads"), Some(2.0));
    assert_eq!(
        get(&project, "r1_ping"),
        Some(2.0),
        "nova instância religada"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn failed_scene_load_keeps_current_world() {
    let dir = scratch("fail");
    let mut project = Project::build(&dir, 42).unwrap();
    project.run_frames(1).unwrap();
    let before = project.world.lock().unwrap().active().len();
    let err = project.load_scene("missing").unwrap_err();
    assert_eq!(err.code, "E030");
    let world = project.world.lock().unwrap();
    assert_eq!(world.active().len(), before, "cena atual permanece");
    assert!(world.resolve("r1").is_some());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn event_scope_only_delivers_to_interested_controllers() {
    let dir = scratch("interest");
    let mut project = Project::build(&dir, 42).unwrap();
    project.load_scene("two").unwrap();
    project.run_frames(5).unwrap();
    assert!(get(&project, "r1_ping").is_some());
    assert_eq!(get(&project, "r2_ping"), None, "r2 não interessado em ping");
    assert!(
        get(&project, "r2_pong").unwrap_or(0.0) >= 1.0,
        "r2 recebe pong"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn global_on_event_error_is_reported_instead_of_swallowed() {
    let dir = scratch("global-on-event");
    std::fs::write(
        dir.join("main.luau"),
        "function update(dt)\n  evt.emit(\"ping\", {})\nend\nfunction on_event(name, payload)\n  error(\"boom-global\")\nend\n",
    )
    .unwrap();
    let mut project = Project::build(&dir, 42).unwrap();
    let err = project.run_frames(3).unwrap_err();
    assert_eq!(err.code, "E050", "{err}");
    assert!(err.msg.contains("boom-global"), "{}", err.msg);
    std::fs::remove_dir_all(&dir).ok();
}
