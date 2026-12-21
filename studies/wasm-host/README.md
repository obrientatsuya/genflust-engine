# Wasm host study (phase 11 / ENG-11-02)

Dev-only, isolated Cargo workspace (`[workspace]` empty) proving a **real**
WebAssembly runtime boundary without touching the engine runtime or its
`Cargo.lock`:

- Runtime: `wasmi = 2.0.6` (pure Rust interpreter; `default-features = false`,
  features `stable,std,validate,auto-dispatch`). Not a dependency of the engine
  workspace.
- Guests: WAT files in `guests/` compiled at build time by `build.rs` using
  `wat` as a build-dependency (not present in the release host binary).
- Host boundary: `HostConfig { memory_bytes, fuel_per_call }` (default 128 KiB,
  1,000,000 fuel); `StoreLimits` memory/table/instance caps; fuel metering;
  only `env.log(i32)` import exists; ABI global `abi == 1` required.

## Commands

```bash
cargo test --manifest-path studies/wasm-host/Cargo.toml --locked
cargo run --release --locked --manifest-path studies/wasm-host/Cargo.toml --bin report
cargo check --manifest-path studies/wasm-host/Cargo.toml --target x86_64-unknown-linux-gnu --all-targets
```

CI runs the test command on Ubuntu and Windows (`.github/workflows/ci.yml`).
Local execution is Windows x86_64 (no WSL/Docker on the study machine); Linux
was verified by cross-target check.

## Results

Windows x86_64, rustc 1.99.1, release report (5 runs, range):

```text
wasm_study runtime=wasmi-2.0.6 os=windows arch=x86_64 host_binary_bytes=1519104
valid_wasm_bytes=126 compile_us=6.98..7.44 instantiate_us=32.15..33.66
run_call_ns=110.5..111.3 host_log_calls=100000 fuel_used_last_call=12
```

- Host release binary `report.exe`: **1,519,104 bytes (1.45 MiB)**; compared to
  engine release `5,242,880 bytes (5.00 MiB)`: sum 6,761,984 bytes, exceeding
  the 5 MB runtime target even before integration.
- Normal runtime dependency graph (`cargo tree -e normal --prefix none`):
  `wasmi`, `spin`, `wasmi_collections`, `wasmi_core`, `libm`, `wasmi_ir`,
  `wasmparser`, `bitflags` (8 crates) plus the study crate. Lockfile total 31
  packages includes build-time `wat/wast/wasm-encoder` and `serde` tooling; none
  of `wat` is linked into the release report binary.
- `tests/sandbox.rs` (3 tests):
  - valid guest runs real Wasm bytecode: `run(5) == 10`, writes/reads linear
    memory at offset 8, allowed `env.log` call increments host counter, fuel
    consumed, deterministic across fresh instances;
  - truncated/bad magic module fails compile; valid empty module lacks ABI;
    ABI 2 guest rejected (`IncompatibleAbi(2)`); forbidden `env.fs_write` and
    WASI `fd_write` imports fail instantiation (no such host imports exist);
  - 8-page memory module fails limit (128 KiB cap); `memory.grow` past cap
    returns `-1` and memory stays 128 KiB; out-of-bounds load traps after only
    the allowed log; infinite loops trap `OutOfFuel`; `log_then_spin` allows
    exactly one log call then traps without further host access.
- Fuel/cost note: each bounded `run` call uses 12 fuel units in wasmi; a
  per-frame budget can be expressed in fuel and guest loops terminate at the
  trap rather than hanging the host.
