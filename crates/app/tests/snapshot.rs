//! Snapshot completo e rollback: mundo, tick, cena, RNG, sessão e filas.

use std::path::PathBuf;

use app::Project;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-snapshot-{}-{name}-{}",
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
        "name = \"snapshot\"\nscene = \"scenes/main.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "function load() end\nfunction update(dt) end\nfunction draw() end\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("controllers/sender.luau"),
        r#"--!strict
local S = {}
function S.update(self, e, dt)
  if ent.get(e, "sent") ~= 1 then
    ent.set(e, "sent", 1)
    msg.send(e, "ping", {})
  end
end
function S.on_message(self, e, name, payload)
  scene.set("got", (scene.get("got") or 0) + 1)
end
return S
"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("scenes/main.toml"),
        r#"schema = 1
[[entities]]
key = "relay"
preset = "relay"
[entities.controller]
module = "sender"
"#,
    )
    .unwrap();
    dir
}

fn session_get(project: &Project, key: &str) -> Option<f64> {
    let world = project.world.lock().unwrap();
    world.session_get(key).and_then(|v| v.as_f64())
}

#[test]
fn snapshot_roundtrips_and_runs_pending_queues_once() {
    let dir = scratch("roundtrip");
    let path = dir.join("out/snapshot.toml");
    let mut a = Project::build(&dir, 42).unwrap();
    a.run_frames(1).unwrap();
    let snapshot = a.snapshot().unwrap();
    assert_eq!(snapshot.frame, 1);
    assert_eq!(snapshot.scene, "scenes/main.toml");
    assert_eq!(snapshot.bus.messages.len(), 1, "mensagem em voo salva");
    assert_eq!(snapshot.rng, a.rng.lock().unwrap().state());
    a.save_snapshot(&path).unwrap();

    let mut b = Project::build(&dir, 42).unwrap();
    b.restore_file(&path).unwrap();
    assert_eq!(b.snapshot().unwrap(), snapshot, "restore fiel ao arquivo");

    let mut c = Project::build(&dir, 42).unwrap();
    c.restore(&snapshot).unwrap();
    assert_eq!(c.snapshot().unwrap(), snapshot, "restore direto fiel");

    b.run_frames(2).unwrap();
    c.run_frames(2).unwrap();
    assert_eq!(session_get(&b, "got"), Some(1.0));
    assert_eq!(b.snapshot().unwrap().world, c.snapshot().unwrap().world);
    assert_eq!(b.snapshot().unwrap().rng, c.snapshot().unwrap().rng);
    assert_eq!(b.clock.frame, snap_frame(&snapshot) + 2);

    // Depois de consumida, a fila não reentrega.
    b.run_frames(1).unwrap();
    assert_eq!(session_get(&b, "got"), Some(1.0));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn snapshot_rejects_corrupt_schema_without_mutating() {
    let dir = scratch("corrupt");
    let mut project = Project::build(&dir, 42).unwrap();
    project.run_frames(1).unwrap();
    let mut snapshot = project.snapshot().unwrap();
    snapshot.version = 99;
    let frame = project.clock.frame;
    let err = project.restore(&snapshot).unwrap_err();
    assert_eq!(err.code, "E042");
    assert_eq!(project.clock.frame, frame);
    std::fs::remove_dir_all(&dir).ok();
}

fn snap_frame(snapshot: &app::ProjectSnapshot) -> u64 {
    snapshot.frame
}
