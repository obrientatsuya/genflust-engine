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
    assert!(events.iter().all(|event| event.tick <= 1));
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
