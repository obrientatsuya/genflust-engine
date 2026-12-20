//! Phase 11 (ENG-11-02) isolated prototype of a wasm-style host boundary:
//! linear memory cap, bounded fuel, versioned ABI and an explicit host-call
//! allowlist. Test-only model, not a production WASM runtime.
use std::time::Instant;

const MAGIC: u32 = 0x5741_534d;
const HOST_ABI: u8 = 1;
const MAX_MEMORY: usize = 64 * 1024;
const MAX_FUEL: u32 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Store { addr: u32, value: u8 },
    Load { addr: u32 },
    CallHost(u8),
    Loop(u32),
}

#[derive(Debug, Clone)]
struct Module {
    magic: u32,
    abi: u8,
    memory_bytes: u32,
    ops: Vec<Op>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trap {
    BadMagic,
    IncompatibleAbi,
    MemoryLimit,
    OutOfBounds,
    FuelExhausted,
    UnknownImport,
    ForbiddenImport,
}

#[derive(Default)]
struct Host {
    allow: Vec<&'static str>,
    log_calls: u32,
    imports: Vec<&'static str>,
}

impl Host {
    fn new(allow: &[&'static str], imports: &[&'static str]) -> Self {
        Self {
            allow: allow.to_vec(),
            log_calls: 0,
            imports: imports.to_vec(),
        }
    }

    fn call(&mut self, index: u8) -> Result<(), Trap> {
        let name = *self
            .imports
            .get(index as usize)
            .ok_or(Trap::UnknownImport)?;
        if !self.allow.contains(&name) {
            return Err(Trap::ForbiddenImport);
        }
        if name == "log" {
            self.log_calls = self.log_calls.saturating_add(1);
        }
        Ok(())
    }
}

fn run(module: &Module, host: &mut Host, fuel: u32) -> Result<u32, Trap> {
    if module.magic != MAGIC {
        return Err(Trap::BadMagic);
    }
    if module.abi != HOST_ABI {
        return Err(Trap::IncompatibleAbi);
    }
    if module.memory_bytes as usize > MAX_MEMORY {
        return Err(Trap::MemoryLimit);
    }
    let mut memory = vec![0u8; module.memory_bytes as usize];
    let mut remaining = fuel.min(MAX_FUEL);
    let mut result = 0u32;
    for op in &module.ops {
        if remaining == 0 {
            return Err(Trap::FuelExhausted);
        }
        remaining -= 1;
        match *op {
            Op::Store { addr, value } => {
                let slot = &mut memory.get_mut(addr as usize).ok_or(Trap::OutOfBounds)?;
                **slot = value;
            }
            Op::Load { addr } => {
                result = result.wrapping_mul(33).wrapping_add(u32::from(
                    *memory.get(addr as usize).ok_or(Trap::OutOfBounds)?,
                ));
            }
            Op::CallHost(index) => host.call(index)?,
            Op::Loop(steps) => {
                if steps > remaining {
                    return Err(Trap::FuelExhausted);
                }
                remaining -= steps;
                result = result.wrapping_add(steps);
            }
        }
    }
    Ok(result)
}

fn module(ops: Vec<Op>) -> Module {
    Module {
        magic: MAGIC,
        abi: HOST_ABI,
        memory_bytes: 64,
        ops,
    }
}

#[test]
fn valid_guest_stays_in_linear_memory_and_allowlisted_imports() {
    let guest = module(vec![
        Op::Store { addr: 3, value: 7 },
        Op::Load { addr: 3 },
        Op::CallHost(0),
        Op::CallHost(0),
    ]);
    let mut host = Host::new(&["log"], &["log"]);
    assert_eq!(run(&guest, &mut host, MAX_FUEL), Ok(7));
    assert_eq!(host.log_calls, 2);
    // Same module + same host state inputs are deterministic.
    let mut host2 = Host::new(&["log"], &["log"]);
    assert_eq!(run(&guest, &mut host2, MAX_FUEL), Ok(7));
    assert_eq!(host.log_calls, host2.log_calls);
}

#[test]
fn invalid_module_memory_fuel_and_imports_trap_without_host_access() {
    let mut host = Host::new(&["log"], &["log", "fs.write", "env.exec"]);
    let mut bad_magic = module(vec![Op::CallHost(0)]);
    bad_magic.magic = 0;
    assert_eq!(run(&bad_magic, &mut host, MAX_FUEL), Err(Trap::BadMagic));
    assert_eq!(host.log_calls, 0);

    let mut wrong_abi = module(vec![Op::CallHost(0)]);
    wrong_abi.abi = 2;
    assert_eq!(
        run(&wrong_abi, &mut host, MAX_FUEL),
        Err(Trap::IncompatibleAbi)
    );
    assert_eq!(host.log_calls, 0);

    let mut too_much_memory = module(vec![]);
    too_much_memory.memory_bytes = (MAX_MEMORY + 1) as u32;
    assert_eq!(
        run(&too_much_memory, &mut host, MAX_FUEL),
        Err(Trap::MemoryLimit)
    );

    let forbidden = module(vec![Op::CallHost(1)]);
    assert_eq!(
        run(&forbidden, &mut host, MAX_FUEL),
        Err(Trap::ForbiddenImport)
    );
    assert_eq!(host.log_calls, 0);
    let unknown = module(vec![Op::CallHost(99)]);
    assert_eq!(run(&unknown, &mut host, MAX_FUEL), Err(Trap::UnknownImport));
    assert_eq!(host.log_calls, 0);

    let out_of_bounds = module(vec![Op::Store { addr: 64, value: 1 }]);
    assert_eq!(
        run(&out_of_bounds, &mut host, MAX_FUEL),
        Err(Trap::OutOfBounds)
    );
    let runaway = module(vec![Op::Loop(MAX_FUEL), Op::CallHost(0)]);
    assert_eq!(run(&runaway, &mut host, 100), Err(Trap::FuelExhausted));
    assert_eq!(host.log_calls, 0, "trapped guest never reached host call");
    // Even after traps the host allowlist/state is intact for a valid guest.
    let ok = module(vec![Op::CallHost(0)]);
    assert_eq!(run(&ok, &mut host, 10), Ok(0));
    assert_eq!(host.log_calls, 1);
}

#[test]
#[ignore = "study measurement; run with --release --ignored --nocapture"]
fn measure_toy_host_call_latency() {
    let calls = 5_000u32;
    let mut ops = Vec::with_capacity(calls as usize);
    for _ in 0..calls {
        ops.push(Op::CallHost(0));
    }
    let guest = module(ops);
    let mut host = Host::new(&["log"], &["log"]);
    let start = Instant::now();
    let result = run(&guest, &mut host, u32::MAX).unwrap();
    let ns = start.elapsed().as_nanos() as f64 / f64::from(calls);
    println!(
        "wasm_proto_host_calls count={} ns_per_call={ns:.2} checksum={result} log_calls={}",
        calls, host.log_calls
    );
}
