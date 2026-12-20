//! Isolated phase-11 study: a real WebAssembly host prototype using Wasmi
//! 2.0.6 as a dev-only dependency. Not part of the engine runtime/API.
use wasmi::{
    Caller, Config, Engine, Error, Instance, Linker, Memory, Module, Store, StoreLimits,
    StoreLimitsBuilder, TrapCode, TypedFunc, Val,
};

pub const HOST_ABI: i32 = 1;
pub const DEFAULT_MEMORY_BYTES: usize = 128 * 1024;
pub const DEFAULT_FUEL: u64 = 1_000_000;

pub const GUEST_VALID: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/valid.wasm"));
pub const GUEST_ABI2: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/abi2.wasm"));
pub const GUEST_FORBIDDEN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/forbidden.wasm"));
pub const GUEST_WASI: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wasi.wasm"));
pub const GUEST_LOOP: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/loop.wasm"));
pub const GUEST_BIG_MEMORY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/big_memory.wasm"));
pub const GUEST_GROW: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/grow.wasm"));
pub const GUEST_OOB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/oob.wasm"));

#[derive(Debug, Clone)]
pub struct HostConfig {
    pub memory_bytes: usize,
    pub fuel_per_call: u64,
}

impl Default for HostConfig {
    fn default() -> Self {
        Self {
            memory_bytes: DEFAULT_MEMORY_BYTES,
            fuel_per_call: DEFAULT_FUEL,
        }
    }
}

#[derive(Debug)]
pub enum SandboxError {
    Compile(String),
    Instantiate(String),
    MissingAbi,
    IncompatibleAbi(i32),
    MissingFunction(String),
    OutOfFuel,
    Trap(String),
}

impl std::fmt::Display for SandboxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Compile(e) => write!(f, "compile/invalid module: {e}"),
            Self::Instantiate(e) => write!(f, "instantiate/link/memory: {e}"),
            Self::MissingAbi => write!(f, "missing exported `abi` global"),
            Self::IncompatibleAbi(v) => write!(f, "incompatible ABI version {v}"),
            Self::MissingFunction(n) => write!(f, "missing exported function {n}"),
            Self::OutOfFuel => write!(f, "guest exceeded fuel budget"),
            Self::Trap(e) => write!(f, "guest trap: {e}"),
        }
    }
}

impl std::error::Error for SandboxError {}

struct HostState {
    log_calls: u64,
    limits: StoreLimits,
}

pub struct WasmHost {
    engine: Engine,
    config: HostConfig,
}

impl WasmHost {
    pub fn new(config: HostConfig) -> Self {
        let mut cfg = Config::default();
        cfg.consume_fuel(true);
        cfg.allow_start_fn(false);
        Self {
            engine: Engine::new(&cfg),
            config,
        }
    }

    pub fn compile(&self, wasm: &[u8]) -> Result<Module, SandboxError> {
        Module::new(&self.engine, wasm).map_err(|e| SandboxError::Compile(e.to_string()))
    }

    pub fn instantiate(&self, wasm: &[u8]) -> Result<SandboxInstance, SandboxError> {
        let module = self.compile(wasm)?;
        let limits = StoreLimitsBuilder::new()
            .memory_size(self.config.memory_bytes)
            .memories(1)
            .tables(1)
            .table_elements(1024)
            .instances(1)
            .build();
        let mut store = Store::new(
            &self.engine,
            HostState {
                log_calls: 0,
                limits,
            },
        );
        store.limiter(|state| &mut state.limits);
        store
            .set_fuel(self.config.fuel_per_call)
            .map_err(|e| SandboxError::Instantiate(e.to_string()))?;
        let mut linker = <Linker<HostState>>::new(&self.engine);
        // Only this single host function is exposed. No WASI, fs, env, clock
        // or network imports exist in the linker.
        linker
            .func_wrap(
                "env",
                "log",
                |mut caller: Caller<'_, HostState>, value: i32| {
                    let _ = value;
                    caller.data_mut().log_calls += 1;
                },
            )
            .map_err(|e| SandboxError::Instantiate(e.to_string()))?;
        let instance = linker
            .instantiate_and_start(&mut store, &module)
            .map_err(|e| SandboxError::Instantiate(e.to_string()))?;
        let abi = instance
            .get_global(&store, "abi")
            .and_then(|g| match g.get(&store) {
                Val::I32(v) => Some(v),
                _ => None,
            })
            .ok_or(SandboxError::MissingAbi)?;
        if abi != HOST_ABI {
            return Err(SandboxError::IncompatibleAbi(abi));
        }
        let memory = instance.get_memory(&store, "memory");
        Ok(SandboxInstance {
            store,
            instance,
            memory,
            fuel_per_call: self.config.fuel_per_call,
            last_fuel_used: 0,
        })
    }
}

pub struct SandboxInstance {
    store: Store<HostState>,
    instance: Instance,
    memory: Option<Memory>,
    fuel_per_call: u64,
    last_fuel_used: u64,
}

impl SandboxInstance {
    fn typed_i32(&self, name: &str) -> Result<TypedFunc<i32, i32>, SandboxError> {
        self.instance
            .get_typed_func::<i32, i32>(&self.store, name)
            .map_err(|_| SandboxError::MissingFunction(name.to_string()))
    }

    fn typed_unit(&self, name: &str) -> Result<TypedFunc<(), i32>, SandboxError> {
        self.instance
            .get_typed_func::<(), i32>(&self.store, name)
            .map_err(|_| SandboxError::MissingFunction(name.to_string()))
    }

    fn run_with_fuel(&mut self, result: Result<i32, Error>) -> Result<i32, SandboxError> {
        let remaining = self
            .store
            .get_fuel()
            .map_err(|e| SandboxError::Trap(e.to_string()))?;
        self.last_fuel_used = self.fuel_per_call.saturating_sub(remaining);
        match result {
            Ok(v) => Ok(v),
            Err(e) if is_out_of_fuel(&e) => Err(SandboxError::OutOfFuel),
            Err(e) => Err(SandboxError::Trap(e.to_string())),
        }
    }

    pub fn call_i32(&mut self, name: &str, arg: i32) -> Result<i32, SandboxError> {
        let func = self.typed_i32(name)?;
        self.store
            .set_fuel(self.fuel_per_call)
            .map_err(|e| SandboxError::Trap(e.to_string()))?;
        let result = func.call(&mut self.store, arg);
        self.run_with_fuel(result)
    }

    pub fn call_no_args(&mut self, name: &str) -> Result<i32, SandboxError> {
        let func = self.typed_unit(name)?;
        self.store
            .set_fuel(self.fuel_per_call)
            .map_err(|e| SandboxError::Trap(e.to_string()))?;
        let result = func.call(&mut self.store, ());
        self.run_with_fuel(result)
    }

    pub fn log_calls(&self) -> u64 {
        self.store.data().log_calls
    }

    pub fn last_fuel_used(&self) -> u64 {
        self.last_fuel_used
    }

    pub fn memory_len(&self) -> Option<usize> {
        self.memory.map(|m| m.data(&self.store).len())
    }

    pub fn read_memory(&self, offset: usize, len: usize) -> Option<Vec<u8>> {
        let data = self.memory?.data(&self.store);
        data.get(offset..offset + len).map(|s| s.to_vec())
    }
}

fn is_out_of_fuel(err: &Error) -> bool {
    err.as_trap_code() == Some(TrapCode::OutOfFuel)
        || matches!(
            err.kind(),
            wasmi::errors::ErrorKind::Fuel(wasmi::errors::FuelError::OutOfFuel { .. })
                | wasmi::errors::ErrorKind::Memory(wasmi::errors::MemoryError::OutOfFuel { .. })
        )
}
