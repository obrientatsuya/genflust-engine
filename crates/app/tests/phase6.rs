//! Fase 6: juice/áudio opcionais, sidecars TOML, `assets`, `art todo`,
//! `scaffold`, `new --template` (kits), GC e ponte por buffers.

mod common;

use app::Project;
use common::{run_engine, scratch, write};

fn tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

fn output(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn juice_and_audio_are_optional_capabilities() {
    let dir = scratch("juice-audio");
    write(
        &dir,
        "engine.toml",
        "name = \"fx\"\nfeatures = [\"juice\", \"audio\"]\n",
    );
    write(
        &dir,
        "main.luau",
        r#"--!strict
local e
function load() e = ent.new("player", 10, 10) end
function update(dt: number)
  juice.shake(2, 0.1)
  juice.burst(10, 10, "spark", 4)
  juice.hitstop(0.02)
  juice.tween(e, "hp", 3, 0.2, "out")
  snd.play("hit", 0.8)
end
function draw()
  gfx.clear(0)
  local x, y = ent.pos(e)
  gfx.rect(math.floor(x), math.floor(y), 8, 8, 7)
end
"#,
    );
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    let cycle = run_engine(&dir, &["cycle"]);
    assert_eq!(cycle.status.code(), Some(0), "{}", output(&cycle));

    let mut a = Project::build(&dir, 42).unwrap();
    a.run_frames(3).unwrap();
    let hash = a.frame_hash;
    assert!(!a.played_sounds().is_empty());
    assert!(
        a.played_sounds()
            .iter()
            .all(|(name, vol)| name == "hit" && *vol == 0.8)
    );
    let mut b = Project::build(&dir, 42).unwrap();
    b.run_frames(3).unwrap();
    assert_eq!(hash, b.frame_hash, "juice determinístico");
    assert_eq!(a.played_sounds(), b.played_sounds(), "mixer determinístico");
    // Sem as capacidades, o mesmo script falha com E146 e correção.
    let plain = scratch("no-feature");
    write(&plain, "engine.toml", "name = \"plain\"\n");
    write(
        &plain,
        "main.luau",
        "function update(dt) juice.shake(1, 0.1) end\n",
    );
    let out = run_engine(&plain, &["run", "--frames", "1"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(output(&out).contains("E146"), "{}", output(&out));
    assert!(output(&out).contains("juice"));
    let why_dir = scratch("why-audio");
    write(&why_dir, "engine.toml", "name = \"why\"\n");
    write(&why_dir, "main.luau", "function update(dt) end\n");
    let out = run_engine(&why_dir, &["why", "no-sound", "hit"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("capacidade audio ausente"));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&plain).ok();
    std::fs::remove_dir_all(&why_dir).ok();
}

#[test]
fn sidecars_assets_and_art_todo_are_text_and_deterministic() {
    let dir = scratch("assets-meta");
    write(
        &dir,
        "engine.toml",
        "name = \"art\"\nscene = \"scenes/main.toml\"\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n[entities.components.sprite]\nasset = \"missing_hero\"\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    let palette = gfx::Palette::default();
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    gfx::write_indexed_png(
        2,
        2,
        &[1, 2, 3, 0],
        &palette,
        &dir.join("assets/player_idle.png"),
    )
    .unwrap();
    write(
        &dir,
        "assets/player_idle.toml",
        "frames = 4\nfps = 8\npivot = [6, 6]\nhitbox = [2, 2, 8, 8]\ntags = [\"player\"]\n\n[[animation]]\nname = \"idle\"\nfrom = 0\nto = 3\nfps = 8\n",
    );
    let assets = run_engine(&dir, &["assets", "--full"]);
    assert_eq!(assets.status.code(), Some(0), "{}", output(&assets));
    let text = String::from_utf8_lossy(&assets.stdout);
    assert!(text.contains("player_idle"), "{text}");
    assert!(text.contains("2,2,4,8"), "{text}");
    assert!(text.contains("6,6"), "pivô: {text}");
    assert!(text.contains("2,2,8,8"), "hitbox: {text}");
    assert!(text.contains("idle:0-3@8"), "animação: {text}");
    assert!(tokens(&text) <= 300);

    let todo = run_engine(&dir, &["art", "todo"]);
    assert_eq!(todo.status.code(), Some(0), "{}", output(&todo));
    let text = String::from_utf8_lossy(&todo.stdout);
    assert!(text.contains("missing_hero"), "art pendente: {text}");
    let add = run_engine(
        &dir,
        &["art", "todo", "coin", "16x16", "4", "moeda girando"],
    );
    assert_eq!(add.status.code(), Some(0), "{}", output(&add));
    let file = std::fs::read_to_string(dir.join("ART_TODO.md")).unwrap();
    assert!(file.contains("## coin") && file.contains("16x16") && file.contains("4"));
    let again = run_engine(&dir, &["art", "todo", "coin"]);
    assert_eq!(again.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&again.stdout).contains("exists"));
    assert_eq!(
        std::fs::read_to_string(dir.join("ART_TODO.md"))
            .unwrap()
            .matches("## coin")
            .count(),
        1
    );
    assert_eq!(
        run_engine(&dir, &["art", "todo", "Coin!"]).status.code(),
        Some(1)
    );

    // Sidecar inválido/orfão é erro estruturado no check.
    write(&dir, "assets/orphan.toml", "frames = 1\n");
    let check = run_engine(&dir, &["check"]);
    assert_eq!(
        check.status.code(),
        Some(1),
        "órfão é erro: {}",
        output(&check)
    );
    assert!(output(&check).contains("E148"));
    write(
        &dir,
        "assets/player_idle.toml",
        "frames = 4\n[[animation]]\nname = \"\"\n",
    );
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&check.stderr).contains("E148"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn templates_and_scaffold_generate_valid_projects() {
    let base = scratch("templates");
    for template in ["platformer", "topdown", "shmup", "puzzle"] {
        let name = format!("demo_{template}");
        let new = run_engine(&base, &["new", &name, "--template", template]);
        assert_eq!(new.status.code(), Some(0), "{}", output(&new));
        let dir = base.join(&name);
        assert!(
            dir.join("controllers").is_dir(),
            "{template} tem controlador"
        );
        assert_eq!(
            run_engine(&dir, &["check"]).status.code(),
            Some(0),
            "template {template}: {}",
            output(&run_engine(&dir, &["check"]))
        );
        assert_eq!(
            run_engine(&dir, &["cycle"]).status.code(),
            Some(0),
            "template {template}"
        );
    }
    let bad = run_engine(&base, &["new", "bad", "--template", "warp"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("E121"));

    let dir = base.join("demo_platformer");
    for (kind, rel) in [
        ("controller", "controllers/enemy.luau"),
        ("entity", "entities/coin.toml"),
        ("system", "systems/combat.luau"),
        ("scene", "scenes/level2.toml"),
    ] {
        let out = run_engine(&dir, &["scaffold", kind, &format!("x_{kind}")]);
        assert_eq!(out.status.code(), Some(0), "{}", output(&out));
        let expected = rel
            .replace("enemy", "x_controller")
            .replace("coin", "x_entity")
            .replace("combat", "x_system")
            .replace("level2", "x_scene");
        assert!(dir.join(expected).is_file(), "{kind}");
    }
    let duplicate = run_engine(&dir, &["scaffold", "controller", "x_controller"]);
    assert_eq!(duplicate.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&duplicate.stderr).contains("E149"));
    assert_eq!(
        run_engine(&dir, &["scaffold", "nope", "x"]).status.code(),
        Some(1)
    );
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn gc_budget_and_position_buffer_keep_observable_state_stable() {
    let dir = scratch("gc");
    write(
        &dir,
        "engine.toml",
        "name = \"gc\"\nscene = \"scenes/main.toml\"\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"p\"\ntags = [\"p\"]\n[entities.components.transform]\nx = 0\ny = 0\n",
    );
    write(
        &dir,
        "main.luau",
        "--!strict\nfunction update(dt: number)\n  local t = {}\n  for i = 1, 200 do t[i] = tostring(i) end\nend\nfunction draw() gfx.clear(0) end\n",
    );
    let mut project = Project::build(&dir, 42).unwrap();
    project.run_frames(20).unwrap();
    let mut buffer = ecs::PositionBuffer::new();
    let world = project.world.lock().unwrap();
    buffer.sync(&world);
    assert_eq!(buffer.len(), 1);
    let raw = world.active()[0].raw();
    assert_eq!(buffer.position(raw), Some((0.0, 0.0)));
    let capacity = buffer.bytes().len();
    buffer.sync(&world);
    assert_eq!(buffer.bytes().len(), capacity);
    assert_eq!(buffer.epoch(), 2);
    drop(world);
    std::fs::remove_dir_all(&dir).ok();
}
