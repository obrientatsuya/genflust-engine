use std::hint::black_box;
use std::time::Instant;

use wasm_host_study::{GUEST_VALID, HostConfig, WasmHost};

fn main() {
    let host = WasmHost::new(HostConfig::default());
    let compile_iters = 200u32;
    let start = Instant::now();
    for _ in 0..compile_iters {
        let module = host.compile(GUEST_VALID).unwrap();
        black_box(module);
    }
    let compile_us = start.elapsed().as_secs_f64() * 1e6 / f64::from(compile_iters);

    let inst_iters = 500u32;
    let start = Instant::now();
    for _ in 0..inst_iters {
        let inst = host.instantiate(GUEST_VALID).unwrap();
        black_box(inst);
    }
    let instantiate_us = start.elapsed().as_secs_f64() * 1e6 / f64::from(inst_iters);

    let call_iters = 100_000u32;
    let mut guest = host.instantiate(GUEST_VALID).unwrap();
    let start = Instant::now();
    let mut checksum = 0i32;
    for i in 0..call_iters {
        checksum ^= guest.call_i32("run", i as i32).unwrap();
    }
    let call_ns = start.elapsed().as_secs_f64() * 1e9 / f64::from(call_iters);
    let log_calls = guest.log_calls();
    let fuel_used = guest.last_fuel_used();

    let exe = std::env::current_exe().unwrap();
    let binary_bytes = std::fs::metadata(&exe).unwrap().len();
    println!(
        "wasm_study runtime=wasmi-2.0.6 os={} arch={} host_binary_bytes={binary_bytes} valid_wasm_bytes={} compile_us={compile_us:.2} instantiate_us={instantiate_us:.2} run_call_ns={call_ns:.1} host_log_calls={log_calls} fuel_used_last_call={fuel_used} checksum={checksum}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        GUEST_VALID.len()
    );
}
