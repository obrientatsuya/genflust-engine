//! Fase 4: invariantes, rewind/checkpoints, playtest, sessão, hot reload e eval.

mod common;

use std::thread;

use app::{LocalServer, Project, Request, Session};
use common::{bomberman, project, run_engine, scratch, write};

fn moving_project(dir: &std::path::Path) {
    write(
        dir,
        "engine.toml",
        "name = \"move\"\n[input]\nright = [\"right\"]\n",
    );
    write(
        dir,
        "main.luau",
        r#"--!strict
function load() end
function update(dt: number)
  local p = ent.each("player")[1]
  local x, y = ent.pos(p)
  local d = 0
  if input.down("right") then d = 1 end
  ent.set_pos(p, x + d + 1, y)
end
function draw()
  gfx.clear(0)
  local p = ent.each("player")[1]
  local x, y = ent.pos(p)
  gfx.rect(math.floor(x), math.floor(y), 4, 4, 7)
end
"#,
    );
    write(
        dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n",
    );
    write(
        dir,
        "engine.toml",
        "name = \"move\"\nscene = \"scenes/main.toml\"\n[input]\nright = [\"right\"]\n",
    );
}

#[test]
fn invariants_fail_and_respect_schedule() {
    let dir = scratch("invariants");
    write(
        &dir,
        "engine.toml",
        "name = \"inv\"\nscene = \"scenes/main.toml\"\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n[entities.components.props]\nhp = 3\n",
    );
    write(
        &dir,
        "main.luau",
        r#"--!strict
function load() end
function update(dt: number)
  local p = ent.each("player")[1]
  ent.set(p, "hp", (ent.get(p, "hp") or 0) - 1)
end
function draw() gfx.clear(0) end
"#,
    );
    write(
        &dir,
        "invariants.toml",
        "[[invariant]]\nexpr = \"player.hp >= 0\"\n",
    );
    let mut p = Project::build(&dir, 42).unwrap();
    let err = p.run_frames(5).unwrap_err();
    assert_eq!(err.code, "E125");
    assert!(err.msg.contains("frame 4"), "{}", err.msg);
    assert_eq!(p.clock.frame, 3);
    // Integra run/cycle/playtest.
    let run = run_engine(&dir, &["run", "--frames", "5"]);
    assert_eq!(run.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&run.stderr).contains("E125"));
    let cycle = run_engine(&dir, &["cycle"]);
    assert_eq!(cycle.status.code(), Some(1));
    let play = run_engine(&dir, &["playtest", "--frames", "10"]);
    assert_eq!(play.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&play.stderr).contains("E125"));
    // Agenda: janela to=2 ignora a violação posterior.
    write(
        &dir,
        "invariants.toml",
        "[[invariant]]\nexpr = \"player.hp >= 0\"\nto = 2\n",
    );
    let mut p = Project::build(&dir, 42).unwrap();
    p.run_frames(5).unwrap();
    // ent.count e every funcionam.
    write(
        &dir,
        "invariants.toml",
        "[[invariant]]\nexpr = \"ent.count('player') == 1\"\nevery = 2\n",
    );
    let mut p = Project::build(&dir, 42).unwrap();
    p.run_frames(4).unwrap();
    // Custo limitado.
    let many: String = (0..65)
        .map(|_| "[[invariant]]\nexpr = \"tick >= 0\"\n")
        .collect();
    write(&dir, "invariants.toml", &many);
    let err = Project::build(&dir, 42).err().unwrap();
    assert_eq!(err.code, "E124");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn rewind_restores_hash_and_branches_invalidate_future() {
    let dir = scratch("rewind");
    moving_project(&dir);
    let mut p = Project::build(&dir, 42).unwrap();
    p.start_rewind(2, 16).unwrap();
    let mut hashes = std::collections::BTreeMap::new();
    for _ in 0..20 {
        p.run_frames(1).unwrap();
        hashes.insert(p.clock.frame, p.frame_hash);
    }
    assert!(p.rewind_checkpoints() > 2);
    let report = p.rewind_back(7).unwrap();
    assert_eq!((report.from, report.to), (20, 13));
    assert_eq!(report.hash, hashes[&13], "hash do frame alvo idêntico");
    assert_eq!(p.clock.frame, 13);
    // Ramificação: novos inputs invalidam o futuro antigo.
    p.queue_input("right", true);
    p.run_frames(3).unwrap();
    assert_ne!(p.frame_hash, hashes[&16], "novo input muda o futuro");
    // Fora do histórico/retenção.
    let err = p.rewind_back(100).unwrap_err();
    assert_eq!(err.code, "E131");
    let mut q = Project::build(&dir, 42).unwrap();
    q.start_rewind(2, 2).unwrap();
    q.run_frames(20).unwrap();
    let err = q.rewind_back(15).unwrap_err();
    assert_eq!(err.code, "E131");
    assert!(err.msg.contains("retenção"), "{}", err.msg);

    // CLI: rewind N frames e confere hash com execução direta no frame alvo.
    let mut direct = Project::build(&dir, 42).unwrap();
    direct.run_frames(6).unwrap();
    let out = run_engine(&dir, &["rewind", "4", "--frames", "10"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("10,6"), "tabela from/to: {stdout}");
    assert!(stdout.contains(&format!("{:016x}", direct.frame_hash)));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn playtest_detects_objective_symptoms_and_saves_repro() {
    let dir = scratch("playtest");
    moving_project(&dir);
    let ok = run_engine(&dir, &["playtest", "--frames", "20", "--seed", "7"]);
    assert_eq!(
        ok.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let ok2 = run_engine(&dir, &["playtest", "--frames", "20", "--seed", "7"]);
    assert_eq!(ok.stdout, ok2.stdout, "playtest determinístico mesma seed");

    // crash + repro reproduzível
    let crash = scratch("pt-crash");
    project(&crash, "  error(\"boom\")");
    let out = run_engine(&crash, &["playtest", "--frames", "5"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("crash"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("out/playtest.toon"));
    let replay = run_engine(&crash, &["replay", "out/playtest.toon"]);
    assert_eq!(replay.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&replay.stderr).contains("E050"));
    std::fs::remove_dir_all(&crash).ok();

    // NaN em prop
    let nan = scratch("pt-nan");
    project(
        &nan,
        "  local p = ent.each(\"player\")[1]\n  ent.set(p, \"v\", 0/0)\n",
    );
    let out = run_engine(&nan, &["playtest", "--frames", "5"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("nan"));
    std::fs::remove_dir_all(&nan).ok();

    // vazamento de entidades
    let leak = scratch("pt-leak");
    write(
        &leak,
        "engine.toml",
        "name = \"leak\"\n[playtest]\nleak_limit = 20\n",
    );
    write(
        &leak,
        "main.luau",
        "function load() ent.new(\"x\", 0, 0) end\nfunction update(dt) ent.new(\"x\", 1, 1) end\nfunction draw() gfx.clear(0) end\n",
    );
    let out = run_engine(&leak, &["playtest", "--frames", "40"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("entity_leak"));
    std::fs::remove_dir_all(&leak).ok();

    // softlock (sem progresso observável)
    let stall = scratch("pt-stall");
    write(
        &stall,
        "engine.toml",
        "name = \"stall\"\n[playtest]\nstall_frames = 5\n",
    );
    write(
        &stall,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    let out = run_engine(&stall, &["playtest", "--frames", "20"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("softlock"));
    std::fs::remove_dir_all(&stall).ok();

    // timeout
    let timeout = scratch("pt-timeout");
    moving_project(&timeout);
    let out = run_engine(
        &timeout,
        &["playtest", "--frames", "1000000", "--timeout", "0"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("timeout"));
    std::fs::remove_dir_all(&timeout).ok();
}

#[test]
fn session_service_roundtrips_pause_and_recovers() {
    let dir = scratch("session");
    moving_project(&dir);
    let server = LocalServer::bind().unwrap();
    let addr = server.addr;
    let client = thread::spawn(move || {
        let hello = app::request(addr, &Request::Hello).unwrap();
        assert!(hello.ok);
        assert_eq!(hello.protocol, app::PROTOCOL_VERSION);
        assert!(hello.capabilities.contains(&"eval".to_string()));
        let tick = app::request(addr, &Request::Tick { frames: 3 }).unwrap();
        assert!(tick.ok, "{:?}", tick.error);
        assert_eq!(tick.frame, 3);
        let state = app::request(addr, &Request::State).unwrap();
        assert_eq!(state.value.unwrap()["frame"], 3);
        let eval = app::request(
            addr,
            &Request::Eval {
                code: "return 1 + 1".into(),
            },
        )
        .unwrap();
        assert!(eval.ok);
        assert_eq!(eval.value.unwrap(), serde_json::json!(2));
        let _ = app::request(
            addr,
            &Request::Snapshot {
                path: "out/manual.toml".into(),
            },
        )
        .unwrap();
        let shutdown = app::request(addr, &Request::Shutdown).unwrap();
        assert!(shutdown.ok);
        (tick.hash, shutdown.hash)
    });
    let mut session = Session::open(&dir, 42).unwrap();
    server.serve(&mut session, 16).unwrap();
    let (hash_before, hash_shutdown) = client.join().unwrap();
    assert_eq!(hash_before, hash_shutdown);
    assert!(dir.join("out/manual.toml").is_file());
    assert!(dir.join("out/session.toml").is_file());
    let recovered = Session::recover_from(&dir, 42).unwrap();
    assert_eq!(recovered.project.clock.frame, 3);
    assert_eq!(
        format!("{:016x}", recovered.project.frame_hash),
        hash_before
    );

    // Falha pausa a sessão; reload recupera da fronteira confirmada.
    let bad = scratch("session-pause");
    write(&bad, "engine.toml", "name = \"p\"\n");
    write(
        &bad,
        "main.luau",
        "function load() end\nfunction update(dt) error(\"boom\") end\nfunction draw() gfx.clear(0) end\n",
    );
    let mut s = Session::open(&bad, 42).unwrap();
    let failed = s.handle(Request::Tick { frames: 1 });
    assert!(!failed.ok);
    assert_eq!(failed.error.as_ref().unwrap().code, "E050");
    assert!(s.paused());
    let blocked = s.handle(Request::Tick { frames: 1 });
    assert_eq!(blocked.error.as_ref().unwrap().code, "E138");
    write(
        &bad,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    let reload = s.handle(Request::Reload);
    assert!(reload.ok, "{:?}", reload.error);
    assert!(!s.paused());
    let tick = s.handle(Request::Tick { frames: 1 });
    assert!(tick.ok);
    assert_eq!(tick.frame, 1);
    std::fs::remove_dir_all(&bad).ok();
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn hot_reload_preserves_world_and_failure_keeps_old_vm() {
    let dir = scratch("hot");
    let source = |v: i32| {
        format!(
            r#"--!strict
function load() end
function update(dt: number)
  local p = ent.each("player")[1]
  ent.set(p, "n", (ent.get(p, "n") or 0) + 1)
  ent.set(p, "v", {v})
end
function draw() gfx.clear(0) end
"#
        )
    };
    write(&dir, "engine.toml", "name = \"hot\"\n");
    write(
        &dir,
        "main.luau",
        r#"--!strict
function load() ent.new("player", 5, 5) end
function update(dt: number)
  local p = ent.each("player")[1]
  ent.set(p, "n", (ent.get(p, "n") or 0) + 1)
  ent.set(p, "v", 1)
end
function draw() gfx.clear(0) end
"#,
    );
    let prop = |p: &Project, key: &str| {
        let world = p.world.lock().unwrap();
        let e = world.by_tag("player")[0];
        world.props(e).unwrap().get(key).cloned()
    };
    let mut p = Project::build(&dir, 42).unwrap();
    p.run_frames(2).unwrap();
    assert_eq!(prop(&p, "n"), Some(ecs::PropValue::Int(2)));
    let hash_before = p.code_hash().to_string();
    write(&dir, "main.luau", &source(2));
    p.hot_reload().unwrap();
    assert_ne!(p.code_hash(), hash_before);
    p.run_frames(1).unwrap();
    assert_eq!(
        prop(&p, "n"),
        Some(ecs::PropValue::Int(3)),
        "dados preservados"
    );
    assert_eq!(prop(&p, "v"), Some(ecs::PropValue::Int(2)), "código novo");
    // Falha de reload mantém VM anterior intacta.
    write(&dir, "main.luau", "function update(dt) ??? end\n");
    let err = p.hot_reload().unwrap_err();
    assert_eq!(err.code, "E050");
    p.run_frames(1).unwrap();
    assert_eq!(
        prop(&p, "v"),
        Some(ecs::PropValue::Int(2)),
        "VM antiga segue"
    );
    assert_eq!(prop(&p, "n"), Some(ecs::PropValue::Int(4)));
    write(&dir, "main.luau", &source(3));
    p.hot_reload().unwrap();
    p.run_frames(1).unwrap();
    assert_eq!(prop(&p, "v"), Some(ecs::PropValue::Int(3)));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn eval_inspects_mutates_and_rolls_back_on_error() {
    let dir = scratch("eval");
    write(&dir, "engine.toml", "name = \"eval\"\n");
    write(
        &dir,
        "main.luau",
        "function load() ent.new(\"player\", 10, 20) end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    let out = run_engine(&dir, &["eval", "return 1 + 1"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("result: 2"));
    let mut p = Project::build(&dir, 42).unwrap();
    let value = p
        .eval("local e = ent.each('player')[1] ent.set(e, 'x', 7) return ent.get(e, 'x')")
        .unwrap();
    assert_eq!(format!("{value:?}"), "Int(7)");
    let before = p.state_hash().unwrap();
    let err = p
        .eval("local e = ent.each('player')[1] ent.set(e, 'x', 99) error('falha')")
        .unwrap_err();
    assert_eq!(err.code, "E054");
    assert_eq!(
        p.state_hash().unwrap(),
        before,
        "eval falho não deixa mutação parcial"
    );
    let out = run_engine(&dir, &["eval", "error('x')"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("E054"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn dev_cli_runs_headless_and_reports_ok() {
    let out = run_engine(&bomberman(), &["dev", "--frames", "3"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("dev: ok"));
}

#[test]
fn failed_eval_discards_pending_scene_load() {
    let dir = scratch("eval-scene");
    write(
        &dir,
        "engine.toml",
        "name = \"evs\"\nscene = \"scenes/main.toml\"\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() end\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"a\"\ntags = [\"a\"]\n",
    );
    write(
        &dir,
        "scenes/two.toml",
        "schema = 1\n[[entities]]\nkey = \"b\"\ntags = [\"b\"]\n",
    );
    let mut p = Project::build(&dir, 42).unwrap();
    p.run_frames(1).unwrap();
    assert_eq!(p.scene, "scenes/main.toml");
    let err = p.eval("scene.load('two')\nerror('falha')").unwrap_err();
    assert_eq!(err.code, "E054");
    p.run_frames(1).unwrap();
    assert_eq!(
        p.scene, "scenes/main.toml",
        "eval falho não pode deixar scene.load pendente para o próximo tick"
    );
    // Um eval que só pede a troca continua valendo.
    p.eval("scene.load('two')").unwrap();
    p.run_frames(1).unwrap();
    assert_eq!(p.scene, "two");
    std::fs::remove_dir_all(&dir).ok();
}
