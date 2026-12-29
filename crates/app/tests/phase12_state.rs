//! ENG-12-03/04: snapshot de controladores Luau, restore sem efeitos e input
//! por jogador/tick. Testes padrão (sem feature net).

use std::path::{Path, PathBuf};

use app::Project;
use ecs::{EntityId, PropValue, World};

fn prop_int(w: &World, id: EntityId, key: &str) -> Option<i64> {
    match w.props(id).ok()?.get(key)? {
        PropValue::Int(v) => Some(*v),
        _ => None,
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p12-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join("controllers")).unwrap();
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    dir
}

fn bomberman() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/bomberman")
        .canonicalize()
        .unwrap()
}

#[test]
fn controller_state_roundtrips_without_rerunning_callbacks() {
    let dir = scratch("ctrl");
    std::fs::write(
        dir.join("engine.toml"),
        "name = \"ctrl\"\nscene = \"scenes/main.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "function load() end\nfunction update(dt) end\nfunction draw() end\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("controllers/state_ctrl.luau"),
        r#"--!strict
local C = {}
function C.new(e)
  return { n = 0, cfg = { label = "x", flags = { ok = true }, nums = { 1, 2, 3 } } }
end
function C.load(self, e)
  scene.set("loads", (scene.get("loads") or 0) + 1)
end
function C.update(self, e, dt)
  self.n += 1
  self.cfg.label = "v" .. tostring(self.n)
  ent.set(e, "n", self.n)
end
return C
"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("scenes/main.toml"),
        r#"schema = 1
[[entities]]
key = "obj"
preset = "relay"
[entities.components.transform]
x = 1.0
y = 2.0
[entities.controller]
module = "state_ctrl"
"#,
    )
    .unwrap();
    let mut a = Project::build(&dir, 42).unwrap();
    a.run_frames(2).unwrap();
    let snap = a.snapshot().unwrap();
    assert!(snap.controller_states.contains_key("obj"));
    assert_eq!(snap.version, 2);
    let loads = {
        let w = a.world.lock().unwrap();
        w.session_get("loads").and_then(|v| v.as_f64())
    };
    assert!(loads.is_some());

    let mut b = Project::build(&dir, 42).unwrap();
    b.restore(&snap).unwrap();
    assert_eq!(
        b.snapshot().unwrap(),
        snap,
        "estado self/tabelas aninhadas roundtrip"
    );
    b.run_frames(2).unwrap();
    let b_hash = b.frame_hash;
    let b_state = b.state_hash().unwrap();
    a.restore(&snap).unwrap();
    a.run_frames(2).unwrap();
    assert_eq!(a.frame_hash, b_hash);
    assert_eq!(a.state_hash().unwrap(), b_state);
    assert_eq!(
        b.snapshot().unwrap().controller_states,
        a.snapshot().unwrap().controller_states
    );
    assert_eq!(
        {
            let w = a.world.lock().unwrap();
            w.session_get("loads").and_then(|v| v.as_f64())
        },
        loads,
        "restore não pode reexecutar load()"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn controller_snapshot_rejects_non_serializable_and_missing_state() {
    let dir = scratch("bad");
    std::fs::write(dir.join("engine.toml"), "name = \"bad\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "--!strict\nfunction load()\n  local e = ent.new(\"c\", 0, 0)\n  ent.set(e, \"k\", 0)\nend\nfunction update(dt) end\nfunction draw() end\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("controllers/bad.luau"),
        "local B = {}\nfunction B.new(e) return { fn = function() end } end\nfunction B.update(self, e, dt) end\nreturn B\n",
    )
    .unwrap();
    // Controller via ent.new? ent.new uses tag only; use scene to attach bad controller.
    std::fs::remove_file(dir.join("main.luau")).unwrap();
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "--!strict\nfunction load() end\nfunction update(dt) end\nfunction draw() end\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("scenes/main.toml"),
        "schema = 1\n[[entities]]\nkey = \"bad\"\npreset = \"relay\"\n[entities.components.transform]\nx = 0.0\ny = 0.0\n[entities.controller]\nmodule = \"bad\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("engine.toml"),
        "name = \"bad\"\nscene = \"scenes/main.toml\"\n",
    )
    .unwrap();
    let mut p = Project::build(&dir, 42).unwrap();
    p.run_frames(1).unwrap();
    let err = p.snapshot().unwrap_err();
    assert_eq!(err.code, "E180");
    // Snapshot válido sem o estado do controlador é rejeitado no restore.
    let dir2 = scratch("missing");
    std::fs::write(
        dir2.join("engine.toml"),
        "name = \"missing\"\nscene = \"scenes/main.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        dir2.join("main.luau"),
        "function load() end\nfunction update(dt) end\nfunction draw() end\n",
    )
    .unwrap();
    std::fs::write(
        dir2.join("controllers/ok.luau"),
        "local C={}\nfunction C.new(e) return { n = 1 } end\nfunction C.update(self,e,dt) self.n += 1 end\nreturn C\n",
    )
    .unwrap();
    std::fs::write(
        dir2.join("scenes/main.toml"),
        "schema = 1\n[[entities]]\nkey = \"a\"\npreset = \"relay\"\n[entities.components.transform]\nx = 0.0\ny = 0.0\n[entities.controller]\nmodule = \"ok\"\n",
    )
    .unwrap();
    let mut q = Project::build(&dir2, 42).unwrap();
    q.run_frames(1).unwrap();
    let mut snap = q.snapshot().unwrap();
    snap.controller_states.clear();
    let mut r = Project::build(&dir2, 42).unwrap();
    let before = r.snapshot().unwrap();
    let err = r.restore(&snap).unwrap_err();
    assert_eq!(err.code, "E181");
    assert_eq!(
        r.snapshot().unwrap().world,
        before.world,
        "restore inv?lido n?o muta o mundo"
    );
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&dir2).ok();
}

#[test]
fn bomberman_controller_rollback_is_deterministic() {
    let dir = bomberman();
    let mut p = Project::build(&dir, 42).unwrap();
    p.run_frames(20).unwrap();
    let snap = p.snapshot().unwrap();
    assert!(!snap.controller_states.is_empty());
    p.run_frames(12).unwrap();
    let expected_hash = p.frame_hash;
    let expected_state = p.state_hash().unwrap();
    p.restore(&snap).unwrap();
    p.run_frames(12).unwrap();
    assert_eq!(p.frame_hash, expected_hash);
    assert_eq!(p.state_hash().unwrap(), expected_state);
}

#[test]
fn per_player_input_flows_through_tick_and_snapshot() {
    let dir = scratch("input");
    std::fs::write(dir.join("engine.toml"), "name = \"input\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"--!strict
function load()
  ent.new("a", 0, 0)
  ent.new("b", 1, 0)
end
function update(dt)
  local a = ent.each("a")[1]
  local b = ent.each("b")[1]
  if a then
    if input.pressed("jump", 0) then
      ent.set(a, "p", (ent.get(a, "p") or 0) + 1)
    end
    if input.down("right", 0) then
      ent.set(a, "right", (ent.get(a, "right") or 0) + 1)
    end
  end
  if b then
    if input.down("right", 1) then
      ent.set(b, "right", (ent.get(b, "right") or 0) + 1)
    end
    if input.pressed("jump", 1) then
      ent.set(b, "p", (ent.get(b, "p") or 0) + 1)
    end
  end
end
function draw() gfx.clear(0) end
"#,
    )
    .unwrap();
    let mut p = Project::build(&dir, 42).unwrap();
    p.run_frames(0).unwrap();
    p.queue_input_for(1, "right", true);
    p.run_frames(1).unwrap();
    {
        let w = p.world.lock().unwrap();
        let a = w.by_tag("a")[0];
        let b = w.by_tag("b")[0];
        assert_eq!(prop_int(&w, a, "right"), None);
        assert_eq!(prop_int(&w, b, "right"), Some(1));
    }
    p.queue_input_for(0, "jump", true);
    p.queue_input_for(1, "jump", true);
    p.run_frames(1).unwrap();
    {
        let w = p.world.lock().unwrap();
        let a = w.by_tag("a")[0];
        let b = w.by_tag("b")[0];
        assert_eq!(prop_int(&w, a, "p"), Some(1));
        assert_eq!(prop_int(&w, b, "p"), Some(1));
    }
    let snap = p.snapshot().unwrap();
    assert!(snap.input_snapshot.is_some());
    p.run_frames(3).unwrap();
    let expected_hash = p.frame_hash;
    let expected_state = p.state_hash().unwrap();
    p.restore(&snap).unwrap();
    p.run_frames(3).unwrap();
    assert_eq!(p.frame_hash, expected_hash);
    assert_eq!(p.state_hash().unwrap(), expected_state);
    // Primeiro tick com ticks explícitos por jogador e replay puro.
    p.restore(&snap).unwrap();
    p.tick_with_inputs(&[(1, "right".into(), false), (1, "jump".into(), true)])
        .unwrap();
    let first_hash = p.frame_hash;
    p.restore(&snap).unwrap();
    p.tick_with_inputs(&[(1, "right".into(), false), (1, "jump".into(), true)])
        .unwrap();
    assert_eq!(p.frame_hash, first_hash);
    std::fs::remove_dir_all(&dir).ok();
}
