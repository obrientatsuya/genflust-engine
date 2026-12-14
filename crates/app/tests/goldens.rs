//! Fase 4 (ENG-04-12): matriz de determinismo/golden hashes compartilhada
//! entre Linux e Windows. Política: regenerar só com `GEN_FIXTURE=1 cargo
//! test -p app --test goldens`, revisar o diff e commitar o MESMO arquivo
//! `tests/fixtures/fase4_matrix.txt` para os dois SOs (ver docs/fase4.md).

mod common;

use std::collections::BTreeMap;
use std::path::PathBuf;

use app::Project;
use common::{bomberman, hello};

fn scenario(name: &str) -> (u64, u64) {
    match name {
        "hello_60" => {
            let mut p = Project::build(&hello(), 42).unwrap();
            p.run_frames(60).unwrap();
            (p.frame_hash, p.state_hash().unwrap())
        }
        "bomberman_120_seed42" => {
            let mut p = Project::build(&bomberman(), 42).unwrap();
            p.run_frames(120).unwrap();
            (p.frame_hash, p.state_hash().unwrap())
        }
        "bomberman_60_seed7" => {
            let mut p = Project::build(&bomberman(), 7).unwrap();
            p.run_frames(60).unwrap();
            (p.frame_hash, p.state_hash().unwrap())
        }
        "bomberman_60_bomb_input" => {
            let mut p = Project::build(&bomberman(), 42).unwrap();
            p.queue_input("bomb", true);
            p.run_frames(1).unwrap();
            p.queue_input("bomb", false);
            p.run_frames(59).unwrap();
            (p.frame_hash, p.state_hash().unwrap())
        }
        "bomberman_snapshot_restore_120" => {
            let mut a = Project::build(&bomberman(), 42).unwrap();
            a.run_frames(60).unwrap();
            let snap = a.snapshot().unwrap();
            let mut b = Project::build(&bomberman(), 42).unwrap();
            b.restore(&snap).unwrap();
            b.run_frames(60).unwrap();
            (b.frame_hash, b.state_hash().unwrap())
        }
        "bomberman_rewind_13" => {
            let mut p = Project::build(&bomberman(), 42).unwrap();
            p.start_rewind(2, 16).unwrap();
            p.run_frames(20).unwrap();
            let report = p.rewind_back(7).unwrap();
            (report.hash, p.state_hash().unwrap())
        }
        other => panic!("cenário desconhecido: {other}"),
    }
}

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fase4_matrix.txt")
}

fn load_fixture() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let text = std::fs::read_to_string(fixture_path()).unwrap_or_default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            map.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    map
}

const KEYS: &[&str] = &[
    "hello_60_frame",
    "hello_60_state",
    "bomberman_120_seed42",
    "bomberman_60_seed7",
    "bomberman_60_bomb_input",
    "bomberman_snapshot_restore_120",
    "bomberman_rewind_13",
];

fn value_for(key: &str) -> String {
    let base = key
        .strip_suffix("_frame")
        .or_else(|| key.strip_suffix("_state"))
        .unwrap_or(key);
    let (frame_hash, state_hash) = scenario(base);
    if key.ends_with("_frame") {
        format!("{frame_hash:016x}")
    } else if key.ends_with("_state") {
        format!("{state_hash:016x}")
    } else {
        format!("{frame_hash:016x}")
    }
}

#[test]
fn golden_matrix_matches_between_windows_and_linux() {
    if std::env::var("GEN_FIXTURE").is_ok() {
        let mut out = String::from(
            "# Gerado por GEN_FIXTURE=1 cargo test -p app --test goldens (ENG-04-12).\n# Mesmo arquivo vale para Linux e Windows; política em docs/fase4.md.\n",
        );
        for key in KEYS {
            out.push_str(&format!("{key}={}\n", value_for(key)));
        }
        std::fs::write(fixture_path(), out).unwrap();
    }
    let fixture = load_fixture();
    let mut failures = Vec::new();
    for key in KEYS {
        let actual = value_for(key);
        match fixture.get(*key) {
            Some(expected) if expected == &actual => {}
            Some(expected) => failures.push(format!("{key}: esperado {expected}, obtido {actual}")),
            None => failures.push(format!(
                "{key}: ausente na fixture (regenere com GEN_FIXTURE=1)"
            )),
        }
    }
    assert!(
        failures.is_empty(),
        "golden divergiu:\n{}\nPolítica: regenere com GEN_FIXTURE=1 cargo test -p app --test goldens e revise o diff (docs/fase4.md).",
        failures.join("\n")
    );
}

fn stateful_project(dir: &std::path::Path) {
    common::write(
        dir,
        "engine.toml",
        "name = \"state\"\nscene = \"scenes/main.toml\"\n",
    );
    common::write(
        dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n[entities.components.props]\nn = 0\n",
    );
    common::write(
        dir,
        "main.luau",
        r#"--!strict
function load() end
function update(dt: number)
  local p = ent.each("player")[1]
  local n = (ent.get(p, "n") or 0) + 1 + rnd(3)
  ent.set(p, "n", n)
  ent.set(p, "r", rnd(100))
  scene.set("acc", (scene.get("acc") or 0) + 1)
end
function draw()
  gfx.clear(0)
  local p = ent.each("player")[1]
  local n = ent.get(p, "n") or 0
  gfx.rect((n % 300), 10, 4, 4, 7)
end
"#,
    );
}

#[test]
fn canonical_state_hash_changes_with_state_and_restore_continues() {
    let dir = common::scratch("golden-state");
    stateful_project(&dir);
    let mut a = Project::build(&dir, 42).unwrap();
    a.run_frames(5).unwrap();
    let h5 = a.state_hash().unwrap();
    a.run_frames(1).unwrap();
    let h6 = a.state_hash().unwrap();
    assert_ne!(h5, h6);
    let snap = a.snapshot().unwrap();
    let mut b = Project::build(&dir, 42).unwrap();
    b.restore(&snap).unwrap();
    assert_eq!(b.state_hash().unwrap(), h6);
    b.run_frames(10).unwrap();
    a.run_frames(10).unwrap();
    assert_eq!(
        b.frame_hash, a.frame_hash,
        "continuação idêntica após restore"
    );
    assert_eq!(b.state_hash().unwrap(), a.state_hash().unwrap());
    // Observação on/off não altera hash nem estado canônico.
    let mut obs = Project::build(&dir, 42).unwrap();
    let _sub = obs.events.subscribe();
    obs.run_frames(16).unwrap();
    assert_eq!(obs.frame_hash, a.frame_hash);
    assert_eq!(obs.state_hash().unwrap(), a.state_hash().unwrap());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn replay_matrix_records_and_replays_same_hash_per_seed() {
    for seed in [42u64, 7u64] {
        let dir = common::scratch(&format!("replay-matrix-{seed}"));
        common::write(
            &dir,
            "engine.toml",
            "name = \"matrix\"\n[input]\nright = [\"right\"]\njump = [\"space\"]\n",
        );
        common::write(
            &dir,
            "main.luau",
            r#"--!strict
local p: number = 0
function load() p = ent.new("player", 0, 0) end
function update(dt: number)
  local e = ent.each("player")[1]
  local x, y = ent.pos(e)
  local dx = 0
  if input.down("right") then dx = 1 end
  local dy = 0
  if input.down("jump") then dy = -1 end
  ent.set_pos(e, x + 1 + dx, y + dy + rnd(2))
end
function draw()
  gfx.clear(0)
  local e = ent.each("player")[1]
  local x, y = ent.pos(e)
  gfx.rect(math.floor(x), math.floor(y), 4, 4, 7)
end
"#,
        );
        let toon = dir.join("out/inputs.toon");
        let mut p = Project::build(&dir, seed).unwrap();
        p.start_recording(&toon).unwrap();
        p.queue_input("right", true);
        p.run_frames(1).unwrap();
        p.queue_input("jump", true);
        p.run_frames(1).unwrap();
        p.queue_input("right", false);
        p.run_frames(4).unwrap();
        p.queue_input("jump", false);
        p.run_frames(6).unwrap();
        p.finish_recording().unwrap();
        let expected = format!("{:016x}", p.frame_hash);
        let out = common::run_engine(&dir, &["replay", "out/inputs.toon"]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(String::from_utf8_lossy(&out.stdout).contains(&expected));
        std::fs::remove_dir_all(&dir).ok();
    }
}
