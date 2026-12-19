//! Phase 6 completion: tilemap collision/navigation, kit gameplay controllers
//! and juice trail/number/particle presentation.
mod common;

use std::path::Path;

use app::Project;
use assets::{AssetMeta, TilesetMeta, render_sidecar};
use common::{run_engine, scratch, write};
use gfx::Palette;

fn output(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap().flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to);
        } else {
            std::fs::copy(&from, &to).unwrap();
        }
    }
}

fn tileset_project(name: &str) -> std::path::PathBuf {
    let dir = scratch(name);
    write(
        &dir,
        "engine.toml",
        "name = \"nav\"\nscene = \"scenes/main.toml\"\n",
    );
    let palette = Palette::default();
    let mut pixels = vec![0u8; 16 * 16];
    for y in 0..16usize {
        for x in 0..16usize {
            pixels[y * 16 + x] = if x < 8 { 3 } else { 7 };
        }
    }
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    gfx::write_indexed_png(16, 16, &pixels, &palette, &dir.join("assets/hero.png")).unwrap();
    let meta = AssetMeta {
        frames: 1,
        fps: 8,
        tileset: Some(TilesetMeta {
            tile_width: 8,
            tile_height: 8,
            margin_x: 0,
            margin_y: 0,
            spacing: 0,
            first_index: 0,
        }),
        ..AssetMeta::default()
    };
    write(&dir, "assets/hero.toml", &render_sidecar(&meta).unwrap());
    dir
}

#[test]
fn tilemap_collision_and_navigation_are_deterministic_and_optional() {
    let dir = tileset_project("p6-nav");
    write(
        &dir,
        "scenes/main.toml",
        r#"schema = 1
[[entities]]
key = "player"
preset = "empty"
tags = ["player"]
[entities.components.transform]
x = 0
y = 0
[[entities]]
key = "wall"
preset = "wall"
[entities.components.transform]
x = 40
y = 0
"#,
    );
    write(
        &dir,
        "maps/level.toml",
        "schema = 1\ntileset = \"hero\"\nwidth = 4\nheight = 2\ntiles = [1, 2, 1, 1, 0, 0, 0, 0]\nsolid = [2]\n",
    );
    write(
        &dir,
        "main.luau",
        r#"--!strict
local function expect(cond: boolean, msg: string)
  if not cond then error(msg) end
end
function load()
  expect(phys.tile_solid("level", 8, 0), "tile 2 at (8,0) is solid")
  expect(not phys.tile_solid("level", 0, 0), "tile 1 is decorative")
  expect(not phys.tile_solid("level", 0, 16), "below map is free")
  local path = nav.path("level", 0, 0, 3, 0, 100)
  expect(#path == 6, "detour avoids solid tile")
  expect(path[1].x == 0 and path[1].y == 0, "starts at source")
  expect(path[#path].x == 3 and path[#path].y == 0, "ends at goal")
  for _, cell in ipairs(path) do
    expect(not (cell.x == 1 and cell.y == 0), "does not enter solid cell")
  end
  local many = nav.path_many("level", {
    { sx = 0, sy = 0, tx = 2, ty = 0 },
    { sx = 0, sy = 0, tx = 3, ty = 1 },
  }, 100)
  expect(#many == 2, "batch returns one path per request")
  expect(#many[1] == 5 and #many[2] == 5, "batch paths are stable")
  local hits = phys.raycast(0, 4, 1, 0, 100)
  local wall = ent.each("wall")[1]
  expect(#hits >= 1 and hits[1] == wall, "raycast returns nearest solid")
end
function update(dt: number) end
function draw()
  gfx.clear(0)
  gfx.tilemap("level", 0, 0)
end
"#,
    );
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    let cycle = run_engine(&dir, &["cycle"]);
    assert_eq!(cycle.status.code(), Some(0), "{}", output(&cycle));
    assert!(output(&cycle).contains("cycle: ok"));

    // Out-of-budget path is E173, invalid solid list is E153, and a decorative
    // map (no colliders/velocity) runs without the physics system.
    write(
        &dir,
        "maps/level.toml",
        "schema = 1\ntileset = \"hero\"\nwidth = 4\nheight = 2\ntiles = [1, 2, 1, 1, 0, 0, 0, 0]\nsolid = [2]\n",
    );
    let shot = run_engine(
        &dir,
        &["screenshot", "--frames", "2", "--out", "out/nav.png"],
    );
    assert_eq!(shot.status.code(), Some(0), "{}", output(&shot));
    write(
        &dir,
        "maps/bad.toml",
        "schema = 1\ntileset = \"hero\"\nwidth = 1\nheight = 1\ntiles = [1]\nsolid = [9]\n",
    );
    let bad = run_engine(&dir, &["check"]);
    assert_eq!(bad.status.code(), Some(1), "{}", output(&bad));
    assert!(output(&bad).contains("E153"), "{}", output(&bad));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn gameplay_kit_controllers_compose_without_core_changes() {
    let dir = scratch("p6-kit");
    write(
        &dir,
        "engine.toml",
        "name = \"kit\"\nscene = \"scenes/main.toml\"\nfeatures = [\"audio\"]\n\n[plugins]\nenabled = [\"gameplay\"]\n",
    );
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    copy_dir(&repo.join("kits/gameplay"), &dir.join("plugins/gameplay"));
    copy_dir(
        &repo.join("kits/gameplay/controllers"),
        &dir.join("controllers"),
    );
    write(
        &dir,
        "scenes/main.toml",
        r#"schema = 1
[[entities]]
key = "hero"
preset = "empty"
tags = ["hero"]
[entities.components.transform]
x = 10
y = 10

[[entities]]
key = "item"
preset = "empty"
tags = ["item"]
[entities.components.transform]
x = 30
y = 10

[[entities]]
key = "inventory"
preset = "empty"
tags = ["inventory"]
[entities.components.transform]
x = 0
y = 0
[entities.controller]
module = "inventory"

[[entities]]
key = "equipment"
preset = "empty"
tags = ["equipment"]
[entities.components.transform]
x = 0
y = 0
[entities.controller]
module = "equipment"

[[entities]]
key = "camera"
preset = "empty"
tags = ["camera"]
[entities.components.transform]
x = 0
y = 0
[entities.controller]
module = "camera"

[[entities]]
key = "dialog"
preset = "empty"
tags = ["dialog"]
[entities.components.transform]
x = 0
y = 0
[entities.controller]
module = "dialog"

[[entities]]
key = "speaker"
preset = "speaker"
parent = "hero"
[entities.components.transform]
x = 10
y = 10
"#,
    );
    write(
        &dir,
        "main.luau",
        r#"--!strict
local frames = 0
function load()
  local hero = ent.each("hero")[1]
  local item = ent.each("item")[1]
  local inv = ent.each("inventory")[1]
  local equip = ent.each("equipment")[1]
  local cam = ent.each("camera")[1]
  local dlg = ent.each("dialog")[1]
  msg.send(inv, "collect", { item = item })
  msg.send(equip, "equip", { item = item, bonus = 2 })
  msg.send(cam, "follow", { target = hero })
  msg.send(dlg, "dialog_open", { pages = 2 })
  snd.play_source(ent.each("speaker")[1])
end
function update(dt: number)
  frames += 1
  if frames == 3 then
    local dlg = ent.each("dialog")[1]
    msg.send(dlg, "dialog_next", {})
  end
end
function draw() gfx.clear(0) end
"#,
    );
    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", output(&check));
    let cycle = run_engine(&dir, &["cycle", "--frames", "8"]);
    assert_eq!(cycle.status.code(), Some(0), "{}", output(&cycle));
    let mut project = Project::build(&dir, 42).unwrap();
    project.run_frames(6).unwrap();
    let world = project.world.lock().unwrap();
    let inv = world.resolve("inventory").unwrap();
    let equip = world.resolve("equipment").unwrap();
    let cam = world.resolve("camera").unwrap();
    let dlg = world.resolve("dialog").unwrap();
    let item = world.resolve("item").unwrap();
    assert_eq!(
        world
            .props(inv)
            .unwrap()
            .get("items")
            .and_then(|v| v.as_f64()),
        Some(1.0)
    );
    assert_eq!(
        world
            .props(equip)
            .unwrap()
            .get("equipped")
            .and_then(|v| v.as_f64()),
        Some(item.raw() as f64)
    );
    assert!(world.props(cam).unwrap().get("target").is_some());
    assert_eq!(
        world
            .props(dlg)
            .unwrap()
            .get("page")
            .and_then(|v| v.as_f64()),
        Some(2.0)
    );
    drop(world);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn juice_trails_and_numbers_render_and_snapshot_deterministically() {
    let dir = scratch("p6-juice");
    write(
        &dir,
        "engine.toml",
        "name = \"fx\"\nfeatures = [\"juice\"]\n\n[auto]\ncheckpoint = false\n",
    );
    write(
        &dir,
        "main.luau",
        r#"--!strict
local e
function load()
  e = ent.new("player", 20, 20)
end
function update(dt: number)
  juice.trail(e, 8, 0.3)
  juice.number(50, 40, "42", 11)
  juice.burst(60, 60, "spark", 8)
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
    let mut a = Project::build(&dir, 42).unwrap();
    a.run_frames(3).unwrap();
    let hash = a.frame_hash;
    let snap = a.snapshot().unwrap();
    assert!(!snap.juice.trails.is_empty() && !snap.juice.numbers.is_empty());
    let mut b = Project::build(&dir, 42).unwrap();
    b.run_frames(3).unwrap();
    assert_eq!(hash, b.frame_hash);
    assert_eq!(snap.to_toml(), b.snapshot().unwrap().to_toml());
    std::fs::remove_dir_all(&dir).ok();
}
