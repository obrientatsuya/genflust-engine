//! Fase 3: contratos exercitados pelo Bomberman (controlador, mensagem,
//! bomba, morte/reinício e determinismo).

use std::path::{Path, PathBuf};

use app::Project;
use ecs::Lifecycle;

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("bomberman")
        .canonicalize()
        .unwrap()
}

fn project(seed: u64) -> Project {
    Project::build(&example(), seed).expect("bomberman monta")
}

#[test]
fn player_has_controller_and_persistent_props() {
    let mut p = project(42);
    p.run_frames(1).expect("tick inicial");
    let world = p.world.lock().unwrap();
    let player = world.resolve("player").expect("player da cena");
    assert!(world.controller(player).is_some(), "controlador único");
    assert_eq!(
        world.props(player).unwrap().get("bombs").unwrap().as_f64(),
        Some(1.0)
    );
    assert!(!world.by_tag("wall").is_empty(), "grid montado no load");
}

#[test]
fn movement_is_grid_stable() {
    let mut p = project(42);
    p.run_frames(1).expect("tick inicial");
    p.queue_input("right", true);
    p.run_frames(10).expect("move");
    let world = p.world.lock().unwrap();
    let player = world.resolve("player").unwrap();
    let gx = world.props(player).unwrap().get("gx").unwrap().as_f64();
    assert!(gx.unwrap() > 2.0, "jogador saiu da célula inicial");
    let (x, _) = world.pos(player).unwrap();
    assert_eq!(x.to_f32(), 69.0 + (gx.unwrap() as f32 - 1.0) * 14.0);
}

#[test]
fn bomb_spawns_detonates_and_death_restarts_scene() {
    let mut p = project(42);
    p.run_frames(1).expect("tick inicial");
    p.queue_input("space", true);
    p.run_frames(2).expect("coloca bomba");
    {
        let world = p.world.lock().unwrap();
        assert_eq!(world.by_tag("bomb").len(), 1, "bomba ocupa a célula");
    }
    p.run_frames(95).expect("detona");
    {
        let world = p.world.lock().unwrap();
        assert!(world.by_tag("bomb").is_empty(), "bomba não fica órfã");
    }
    // O jogador parado no centro da explosão morre e a cena reinicia.
    p.run_frames(100).expect("reinicia");
    let world = p.world.lock().unwrap();
    let player = world.resolve("player").expect("player do reinício");
    assert_eq!(
        world.props(player).unwrap().get("alive").unwrap().as_f64(),
        Some(1.0),
        "reinício devolve estado conhecido"
    );
    assert!(world.by_tag("bomb").is_empty(), "sem fila pendente");
    assert_eq!(world.lifecycle(player).unwrap(), Lifecycle::Active);
}

#[test]
fn same_seed_same_hash_and_observations_do_not_change_it() {
    let mut a = project(42);
    a.run_frames(30).expect("run a");
    let hash_a = a.frame_hash;

    let mut b = project(42);
    let sub = b.events.subscribe();
    b.run_frames(30).expect("run b");
    let events = b.events.drain(sub);
    assert!(!events.is_empty(), "observação publica eventos");
    assert_eq!(hash_a, b.frame_hash, "observação on/off não muda hash");
}

#[test]
fn movement_uses_physics_step() {
    let mut p = project(42);
    p.run_frames(1).expect("tick inicial");
    p.queue_input("right", true);
    p.run_frames(2).expect("passo de física + assentamento");
    let world = p.world.lock().unwrap();
    let player = world.resolve("player").unwrap();
    assert_eq!(
        world.pos(player).unwrap().0,
        core::Fixed::from_int(97),
        "Velocity integrada pelo physics::step no mesmo tick"
    );
}

#[test]
fn collection_is_traced_before_the_derived_event() {
    let scenario = std::env::temp_dir().join(format!(
        "genflust-collect-trace-{}.luau",
        std::process::id()
    ));
    std::fs::write(
        &scenario,
        r#"--!strict
function test_update(frame: number)
  if frame == 0 then
    local p = ent.each("player")[1]
    local x, y = ent.pos(p)
    local e = ent.spawn("powerup", x, y)
    ent.set(e, "gx", ent.get(p, "gx"))
    ent.set(e, "gy", ent.get(p, "gy"))
    ent.set(e, "kind", 0)
  end
end
function test() end
"#,
    )
    .unwrap();
    let mut p = project(42);
    let sub = p.events.subscribe();
    p.run_scenario(&scenario, 5).expect("cenário");
    let events = p.events.drain(sub);
    let name_of = |e: &events::Event| -> Option<String> {
        let api::Value::Map(fields) = &e.payload else {
            return None;
        };
        fields.iter().find(|(k, _)| k == "name").and_then(|(_, v)| {
            if let api::Value::Str(s) = v {
                Some(s.clone())
            } else {
                None
            }
        })
    };
    let message = events
        .iter()
        .position(|e| e.kind == "message" && name_of(e).as_deref() == Some("collect"))
        .expect("mensagem collect");
    let derived = events
        .iter()
        .position(|e| e.kind == "event" && name_of(e).as_deref() == Some("collected"))
        .expect("evento collected");
    assert!(message < derived, "coleta seguida pelo evento derivado");
    std::fs::remove_file(&scenario).ok();
}

#[test]
fn message_without_controller_is_diagnosed_not_silent() {
    let dir = std::env::temp_dir().join(format!("genflust-msgdrop-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("engine.toml"), "name = \"msgdrop\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "local e\nlocal sent = false\nfunction load() e = ent.new(\"empty\", 0, 0) end\nfunction update(dt)\n  if not sent then sent = true; msg.send(e, \"x\", {}) end\nend\nfunction draw() end\n",
    )
    .unwrap();
    let mut p = Project::build(&dir, 42).expect("projeto");
    let sub = p.events.subscribe();
    p.run_frames(3).expect("run");
    let events = p.events.drain(sub);
    assert!(
        events.iter().any(|e| e.kind == "message_dropped"),
        "mensagem sem controlador precisa de diagnóstico"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn replay_hash_is_reproducible() {
    let mut a = project(42);
    a.run_frames(20).expect("run a");
    let mut b = project(42);
    b.queue_input("space", true);
    b.run_frames(20).expect("run b");
    assert_ne!(a.frame_hash, b.frame_hash, "input muda o hash");
    let mut c = project(42);
    c.queue_input("space", true);
    c.run_frames(20).expect("run c");
    assert_eq!(b.frame_hash, c.frame_hash, "mesmo input = mesmo hash");
}
