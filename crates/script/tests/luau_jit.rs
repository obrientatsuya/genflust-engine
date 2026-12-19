//! Luau native codegen evaluation (ENG-06-16): opt-in `luau-jit` Cargo feature
//! with interpreter fallback by default; same deterministic result in both.
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use assets::Registry;
use core::{GameBus, Rng};
use ecs::World;
use input::InputState;
use script::ScriptHost;

fn host(source: &str, tag: &str) -> ScriptHost {
    let dir = std::env::temp_dir().join(format!("genflust-jit-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("main.luau");
    std::fs::write(
        &path,
        format!(
            "--!strict\nfunction load() end\nfunction update(dt: number)\n  local s = 0\n  for i = 1, 2000 do s = s + i * dt end\nend\nfunction draw() gfx.clear(0) end\n{source}\n"
        ),
    )
    .unwrap();
    ScriptHost::new(
        &path,
        Arc::new(Mutex::new(World::new())),
        Arc::new(Mutex::new(Rng::new(42))),
        Arc::new(Mutex::new(Vec::new())),
        Arc::new(Mutex::new(Registry::new())),
        Arc::new(Mutex::new(InputState::new())),
        Arc::new(AtomicBool::new(false)),
        Arc::new(Mutex::new(GameBus::default())),
        None,
        None,
    )
    .unwrap()
}

#[test]
fn hot_loop_is_deterministic_with_or_without_native_codegen() {
    let host = host(
        "function hot(n: number): number\n  local s = 0\n  for i = 1, n do s = s + i end\n  return s\nend\n",
        "det",
    );
    host.call_load().unwrap();
    host.call_update().unwrap();
    let value = host
        .eval("local s = 0 for i = 1, 100000 do s = s + i end return s")
        .unwrap();
    assert!(format!("{value:?}").contains("5000050000"), "{value:?}");
}

#[test]
#[ignore]
fn bench_hot_loop() {
    let host = host(
        "function hot(n: number): number\n  local s = 0\n  for i = 1, n do s = s + i * 2 end\n  return s\nend\n",
        "bench",
    );
    host.call_load().unwrap();
    let started = Instant::now();
    for _ in 0..5 {
        let value = host
            .eval("local s = 0 for i = 1, 200000 do s = s + i end return s")
            .unwrap();
        assert!(format!("{value:?}").contains("20000100000"));
    }
    let elapsed = started.elapsed();
    #[cfg(feature = "luau-jit")]
    let mode = "luau-jit";
    #[cfg(not(feature = "luau-jit"))]
    let mode = "interpreter";
    println!(
        "luau-bench mode={mode} eval_5x_ms={:.2}",
        elapsed.as_secs_f64() * 1000.0
    );
}
