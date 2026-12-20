//! Phase 11 (ENG-11-06) isolated networking evaluation using existing
//! deterministic snapshot/restore. No transport or networking API is added.
use std::path::{Path, PathBuf};
use std::time::Instant;

use app::Project;

fn bomberman() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/bomberman")
        .canonicalize()
        .unwrap()
}

fn core_state_project() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p11-net-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("engine.toml"), "name = \"netproto\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "--!strict\nfunction load()\n  local e = ent.new(\"counter\", 0, 0)\n  ent.set(e, \"n\", 0)\nend\nfunction update(dt)\n  local e = ent.each(\"counter\")[1]\n  ent.set(e, \"n\", (ent.get(e, \"n\") or 0) + 1)\n  ent.set(e, \"r\", rnd(1000))\nend\nfunction draw() gfx.clear(0) end\n",
    )
    .unwrap();
    dir
}

#[test]
fn persistent_core_state_rollback_is_deterministic() {
    let root = core_state_project();
    let mut project = Project::build(&root, 42).unwrap();
    project.run_frames(12).unwrap();
    let snap = project.snapshot().unwrap();
    project.run_frames(20).unwrap();
    let continued_hash = project.frame_hash;
    let continued_state = project.state_hash().unwrap();
    project.restore(&snap).unwrap();
    project.run_frames(20).unwrap();
    assert_eq!(project.frame_hash, continued_hash);
    assert_eq!(project.state_hash().unwrap(), continued_state);
    std::fs::remove_dir_all(root).ok();
}

#[test]
#[ignore = "study measurement; run with --release --ignored --nocapture"]
fn measure_replication_rollback_lockstep_tradeoffs() {
    let root = bomberman();
    let mut project = Project::build(&root, 42).unwrap();
    project.run_frames(30).unwrap();
    let snap = project.snapshot().unwrap();
    let snapshot_bytes = snap.to_toml().len();
    project.run_frames(4).unwrap();
    let expected_hash = project.frame_hash;
    let trials = 20u32;
    let rollback_window = 4u64;
    let start = Instant::now();
    for _ in 0..trials {
        project.restore(&snap).unwrap();
        project.run_frames(rollback_window).unwrap();
    }
    let rollback_ms = start.elapsed().as_secs_f64() * 1000.0 / f64::from(trials);
    let rollback_hash_equal = project.frame_hash == expected_hash;

    let input_event_bytes = 24usize;
    let full_state_kbps = snapshot_bytes as f64 * 60.0 / 1024.0;
    let mut p = Project::build(&root, 42).unwrap();
    p.run_frames(60).unwrap();
    let tick_cost_ms = {
        let start = Instant::now();
        for _ in 0..30 {
            p.run_frames(1).unwrap();
        }
        start.elapsed().as_secs_f64() * 1000.0 / 30.0
    };
    println!(
        "network_study game=bomberman snapshot_bytes={snapshot_bytes} full_state_60hz={full_state_kbps:.1} KiB/s rollback_4_ticks_ms={rollback_ms:.3} rollback_hash_equal={rollback_hash_equal} tick_ms={tick_cost_ms:.4} input_event_est_bytes={input_event_bytes} rollback_memory_8frames~={} bytes",
        snapshot_bytes * 8
    );
}
