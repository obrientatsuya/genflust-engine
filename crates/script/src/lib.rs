//! VM Luau (ENGINE_VISION2 §2.5/§4.9): sandbox, callbacks
//! `load()/update(dt)/draw()`, controladores por entidade, mensagens/eventos
//! com entrega no próximo tick e orçamento por interrupção.
//!
//! Estado compartilhado via `Arc<Mutex<...>>`: o `app` é o dono dos dados e
//! o Luau só os enxerga através dos bindings (§3.6-A). Sem `io`/`os`/rede.
mod bind_audio;
mod bind_ent;
mod bind_game;
mod bind_gfx;
mod bind_juice;
mod bind_nav;
mod bindings;
mod callbacks;
mod controller_state;
mod controllers;
mod deliver;
mod errors;
mod eval;
mod plugins;
mod source;
mod state;
mod state_codec;

pub use source::{Chunk, ChunkSource, DirSource, PakSource, compile_chunk, runtime_version};
pub use state::{StateKey, StateValue};

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use api::{Command, EngineError, TICK_DT};
use assets::Registry;
use core::{GameBus, Rng};
use ecs::World;
use input::InputState;
use mlua::{Lua, Value};

use callbacks::Callback;
use controllers::Instance;

/// Orçamento por frame: número máximo de interrupções da VM por callback
/// (§4.9: script lento não trava o loop; loop infinito interrompe aqui).
pub(crate) const INTERRUPT_BUDGET: u64 = 10_000_000;

/// Default Luau heap ceiling (ENG-06-02-S04): overflow becomes E171 instead
/// aborting host; projects can override `[script] memory_limit_kib`.
pub const DEFAULT_MEMORY_LIMIT_BYTES: usize = 64 * 1024 * 1024;

pub struct ScriptHost {
    pub(crate) lua: Lua,
    pub(crate) root: PathBuf,
    pub(crate) source: Arc<dyn ChunkSource>,
    pub(crate) world: Arc<Mutex<World>>,
    pub(crate) rng: Arc<Mutex<Rng>>,
    pub(crate) commands: Arc<Mutex<Vec<Command>>>,
    pub(crate) registry: Arc<Mutex<Registry>>,
    pub(crate) input: Arc<Mutex<InputState>>,
    pub(crate) bus: Arc<Mutex<GameBus>>,
    pub(crate) pending_scene: Arc<Mutex<Option<String>>>,
    pub(crate) last_error: Arc<Mutex<Option<EngineError>>>,
    pub(crate) budget: Arc<AtomicU64>,
    pub(crate) in_draw: Arc<AtomicBool>,
    pub(crate) current: Rc<Cell<Option<u64>>>,
    pub(crate) juice: Option<Arc<Mutex<juice::Juice>>>,
    pub(crate) audio: Option<Arc<Mutex<audio::Mixer>>>,
    pub(crate) memory_limit: usize,
    pub(crate) modules: RefCell<HashMap<String, mlua::Table>>,
    pub(crate) instances: RefCell<std::collections::BTreeMap<u32, Instance>>,
}

impl ScriptHost {
    /// Carrega `main.luau` em modo strict e instala os globals uma única vez.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        main: &Path,
        world: Arc<Mutex<World>>,
        rng: Arc<Mutex<Rng>>,
        commands: Arc<Mutex<Vec<Command>>>,
        registry: Arc<Mutex<Registry>>,
        input: Arc<Mutex<InputState>>,
        in_draw: Arc<AtomicBool>,
        bus: Arc<Mutex<GameBus>>,
        juice: Option<Arc<Mutex<juice::Juice>>>,
        audio: Option<Arc<Mutex<audio::Mixer>>>,
    ) -> Result<Self, EngineError> {
        Self::new_with_limit(
            main,
            world,
            rng,
            commands,
            registry,
            input,
            in_draw,
            bus,
            juice,
            audio,
            DEFAULT_MEMORY_LIMIT_BYTES,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_limit(
        main: &Path,
        world: Arc<Mutex<World>>,
        rng: Arc<Mutex<Rng>>,
        commands: Arc<Mutex<Vec<Command>>>,
        registry: Arc<Mutex<Registry>>,
        input: Arc<Mutex<InputState>>,
        in_draw: Arc<AtomicBool>,
        bus: Arc<Mutex<GameBus>>,
        juice: Option<Arc<Mutex<juice::Juice>>>,
        audio: Option<Arc<Mutex<audio::Mixer>>>,
        memory_limit: usize,
    ) -> Result<Self, EngineError> {
        let root = main.parent().unwrap_or(Path::new(".")).to_path_buf();
        let source = Arc::new(DirSource::new(root.clone()));
        Self::construct(
            source,
            root,
            world,
            rng,
            commands,
            registry,
            input,
            in_draw,
            bus,
            juice,
            audio,
            memory_limit,
        )
    }

    /// Builds a host from an explicit chunk source (`.pak` bytecode or dir).
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_source_limit(
        source: Arc<dyn ChunkSource>,
        root: PathBuf,
        world: Arc<Mutex<World>>,
        rng: Arc<Mutex<Rng>>,
        commands: Arc<Mutex<Vec<Command>>>,
        registry: Arc<Mutex<Registry>>,
        input: Arc<Mutex<InputState>>,
        in_draw: Arc<AtomicBool>,
        bus: Arc<Mutex<GameBus>>,
        juice: Option<Arc<Mutex<juice::Juice>>>,
        audio: Option<Arc<Mutex<audio::Mixer>>>,
        memory_limit: usize,
    ) -> Result<Self, EngineError> {
        Self::construct(
            source,
            root,
            world,
            rng,
            commands,
            registry,
            input,
            in_draw,
            bus,
            juice,
            audio,
            memory_limit,
        )
    }

    /// Schema/type divergence check (ENG-05-03-S03): confirms installed
    /// Luau bindings expose exactly expected module/global function.
    pub fn has_binding(&self, module: &str, name: &str) -> bool {
        let globals = self.lua.globals();
        if module == "global" {
            return matches!(
                globals.get::<mlua::Value>(name),
                Ok(mlua::Value::Function(_))
            );
        }
        let Ok(mlua::Value::Table(table)) = globals.get::<mlua::Value>(module) else {
            return false;
        };
        matches!(table.get::<mlua::Value>(name), Ok(mlua::Value::Function(_)))
    }

    pub fn call_load(&self) -> Result<(), EngineError> {
        self.call(Callback::Load)
    }

    /// `update(dt)` do projeto e, depois, controladores ativos por ID estável.
    pub fn call_update(&self) -> Result<(), EngineError> {
        self.call(Callback::Update)?;
        self.call_controllers_update(TICK_DT)
    }

    pub fn call_draw(&self) -> Result<(), EngineError> {
        self.in_draw.store(true, Ordering::Relaxed);
        let result = self.call(Callback::Draw);
        self.in_draw.store(false, Ordering::Relaxed);
        result
    }

    /// Executa um arquivo de cenário de teste no mesmo sandbox/globals.
    pub fn exec_file(&self, path: &Path) -> Result<(), EngineError> {
        let source = std::fs::read_to_string(path).map_err(|e| {
            EngineError::new(
                "E050",
                format!("não consegui ler {}: {e}", path.display()),
                "verifique o cenário em tests/",
            )
        })?;
        let name = path.display().to_string();
        self.lua
            .load(format!("--!strict\n{source}"))
            .set_name(name.clone())
            .exec()
            .map_err(|e| self.take_error(&name, e))
    }

    /// `test_update(frame)` do cenário (opcional).
    pub fn call_test_update(&self, frame: u64) -> Result<(), EngineError> {
        self.call_optional("test_update", frame)
    }

    /// `test()` do cenário (opcional), executado ao final.
    pub fn call_test_finish(&self) -> Result<(), EngineError> {
        self.call_optional("test", ())
    }

    fn call_optional<A: mlua::IntoLuaMulti>(&self, name: &str, args: A) -> Result<(), EngineError> {
        let value: Value = self
            .lua
            .globals()
            .get(name)
            .map_err(|e| self.take_error("tests", e))?;
        if value.is_nil() {
            return Ok(());
        }
        let func = value.as_function().ok_or_else(|| {
            EngineError::new(
                "E035",
                format!("{name} precisa ser função"),
                "remova ou declare função",
            )
        })?;
        func.call::<()>(args)
            .map_err(|e| self.take_error("tests", e))
    }

    fn call(&self, callback: Callback) -> Result<(), EngineError> {
        self.budget.store(0, Ordering::Relaxed);
        let name = callback.name();
        let result = (|| -> mlua::Result<()> {
            let cb: Value = self.lua.globals().get(name)?;
            if cb.is_nil() {
                return Ok(());
            }
            let func = cb.as_function().ok_or(mlua::Error::RuntimeError(format!(
                "{name} deve ser uma função"
            )))?;
            match callback {
                Callback::Update => {
                    func.call::<()>(TICK_DT)?;
                }
                Callback::Load | Callback::Draw => {
                    func.call::<()>(())?;
                }
            }
            Ok(())
        })();
        result.map_err(|e| self.take_error("main.luau", e))
    }
}
