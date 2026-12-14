//! ENG-02-03: envelopes de observação, spawn/remoção e independência do hash.

use std::path::PathBuf;

use app::Project;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("genflust-events-{}-{name}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn observes_entity_spawn_and_removal() {
    let dir = scratch("lifecycle");
    std::fs::write(dir.join("engine.toml"), "name = \"events\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"--!strict
local probe = ent.new("probe", 0, 0)
local frames = 0

function update(dt)
  frames = frames + 1
  if frames == 1 then
    ent.kill(probe)
  end
end
"#,
    )
    .unwrap();

    let mut project = Project::build(&dir, 42).expect("projeto monta");
    let subscription = project.events.subscribe();
    project.run_frames(2).expect("run");
    let events = project.events.drain(subscription);

    assert!(
        events.iter().any(|event| event.kind == "entity_spawned"),
        "spawn observado: {events:?}"
    );
    assert!(
        events.iter().any(|event| event.kind == "entity_removed"),
        "remoção observada: {events:?}"
    );
    assert_eq!(
        events
            .iter()
            .filter(|event| event.kind == "state_changed")
            .count(),
        2
    );
    assert!(
        events
            .iter()
            .filter(|event| event.kind == "state_changed")
            .all(|event| event.tick <= 1)
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn observation_does_not_change_the_frame_hash() {
    let dir = scratch("hash");
    std::fs::write(dir.join("engine.toml"), "name = \"events\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "function update(dt) end\nfunction draw() gfx.clear(3) end\n",
    )
    .unwrap();

    let mut with = Project::build(&dir, 42).expect("projeto monta");
    let subscription = with.events.subscribe();
    with.run_frames(10).expect("com observador");
    let _ = with.events.drain(subscription);

    let mut without = Project::build(&dir, 42).expect("projeto monta");
    without.run_frames(10).expect("sem observador");

    assert_eq!(
        with.frame_hash, without.frame_hash,
        "observação não pode mudar o hash (R9)"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn observes_run_and_check_events() {
    let dir = scratch("check");
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    std::fs::write(
        dir.join("engine.toml"),
        "name = \"events\"\nscene = \"scenes/demo.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("scenes/demo.toml"),
        r#"schema = 1
[[entities]]
key = "ghost"
[entities.components.transform]
x = 0
y = 0
[entities.components.sprite]
asset = "ghost"
"#,
    )
    .unwrap();
    std::fs::write(dir.join("main.luau"), "function update(dt) end\n").unwrap();

    let mut check_bus = events::EventBus::default();
    let check_sub = check_bus.subscribe();
    let (errors, missing) = app::collect_check(&dir, &mut check_bus, 42).expect("check");
    assert!(errors.is_empty());
    assert_eq!(missing, vec!["ghost".to_string()]);
    let check_events = check_bus.drain(check_sub);
    assert!(
        check_events
            .iter()
            .any(|event| event.kind == "missing_asset"),
        "asset ausente observado: {check_events:?}"
    );
    assert!(check_events.iter().any(|event| event.kind == "check_ok"));

    let mut project = Project::build(&dir, 42).expect("projeto monta");
    let run_sub = project.events.subscribe();
    project.run_frames(1).expect("run");
    let run_events = project.events.drain(run_sub);
    assert!(run_events.iter().any(|event| event.kind == "run_started"));
    assert!(run_events.iter().any(|event| event.kind == "run_finished"));
    assert!(
        run_events
            .iter()
            .any(|event| event.kind == "entity_spawned")
    );
    assert!(run_events.iter().any(|event| event.kind == "state_changed"));
    std::fs::remove_dir_all(&dir).ok();

    let bad = scratch("badcheck");
    std::fs::write(bad.join("engine.toml"), "name = \"badcheck\"\n").unwrap();
    std::fs::write(bad.join("main.luau"), "function update(dt) end end\n").unwrap();
    let mut fail_bus = events::EventBus::default();
    let fail_sub = fail_bus.subscribe();
    let (errors, _) = app::collect_check(&bad, &mut fail_bus, 42).expect("check");
    assert!(!errors.is_empty());
    let fail_events = fail_bus.drain(fail_sub);
    assert!(fail_events.iter().any(|event| event.kind == "error"));
    assert!(fail_events.iter().any(|event| event.kind == "check_fail"));
    std::fs::remove_dir_all(&bad).ok();
}
