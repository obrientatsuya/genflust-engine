//! ENG-02-01: input por tick chega ao Luau e `pressed`/`released` valem só no
//! frame da transição.

use std::path::PathBuf;

use app::Project;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("genflust-input-{}-{name}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn luau_reads_input_down_pressed_and_released() {
    let dir = scratch("luau");
    std::fs::write(
        dir.join("engine.toml"),
        "name = \"input\"\n\n[input]\njump = [\"space\"]\nright = [\"d\"]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"--!strict
local probe = ent.new("probe", 0, 0)

function update(dt)
  if input.down("right") then
    ent.set_vel(probe, 2, 0)
  end
  if input.pressed("jump") then
    ent.set_vel(probe, 1, 0)
  end
  if input.released("jump") then
    ent.set_vel(probe, -1, 0)
  end
end
"#,
    )
    .unwrap();

    let mut project = Project::build(&dir, 42).expect("projeto monta");
    project.input.lock().unwrap().queue("space", true);
    project.run_frames(1).expect("frame 1");

    let probe = project.world.lock().unwrap().by_tag("probe")[0];
    let velocity = project
        .world
        .lock()
        .unwrap()
        .velocity(probe)
        .expect("velocity");
    assert_eq!(
        velocity.x.to_f32(),
        1.0,
        "pressed aplica a intenção do frame"
    );

    project.input.lock().unwrap().queue("space", false);
    project.run_frames(1).expect("frame 2");
    let velocity = project
        .world
        .lock()
        .unwrap()
        .velocity(probe)
        .expect("velocity");
    assert_eq!(
        velocity.x.to_f32(),
        -1.0,
        "released aplica a intenção do frame"
    );

    project.input.lock().unwrap().queue("d", true);
    project.run_frames(1).expect("frame 3");
    let velocity = project
        .world
        .lock()
        .unwrap()
        .velocity(probe)
        .expect("velocity");
    assert_eq!(velocity.x.to_f32(), 2.0, "down mantém a intenção");

    std::fs::remove_dir_all(&dir).ok();
}
