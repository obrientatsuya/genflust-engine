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
mod controllers;
mod deliver;
mod errors;
mod eval;
mod plugins;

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
use mlua::{Lua, Value, VmState};

use callbacks::Callback;
use controllers::Instance;
use errors::script_error;

/// Orçamento por frame: número máximo de interrupções da VM por callback
/// (§4.9: script lento não trava o loop; loop infinito interrompe aqui).
const INTERRUPT_BUDGET: u64 = 10_000_000;

/// Default Luau heap ceiling (ENG-06-02-S04): overflow becomes E171 instead
/// of aborting the host; projects can override `[script] memory_limit_kib`.
pub const DEFAULT_MEMORY_LIMIT_BYTES: usize = 64 * 1024 * 1024;

pub struct ScriptHost {
    pub(crate) lua: Lua,
    pub(crate) root: PathBuf,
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
        let lua = Lua::new();
        lua.sandbox(true)
            .map_err(|e| EngineError::new("E050", format!("sandbox: {e}"), "erro interno"))?;
        lua.set_memory_limit(memory_limit).map_err(|e| {
            EngineError::new(
                "E171",
                format!("não consegui aplicar limite de memória do script: {e}"),
                "reduza [script] memory_limit_kib ou use um build com controle de memória",
            )
        })?;
        let last_error = Arc::new(Mutex::new(None));
        let pending_scene: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let current: Rc<Cell<Option<u64>>> = Rc::new(Cell::new(None));
        bindings::install(
            &lua,
            bindings::Shared {
                world: world.clone(),
                rng: rng.clone(),
                commands: commands.clone(),
                registry: registry.clone(),
                input: input.clone(),
                last_error: last_error.clone(),
                in_draw: in_draw.clone(),
                bus: bus.clone(),
                pending_scene: pending_scene.clone(),
                current: current.clone(),
                juice: juice.clone(),
                audio: audio.clone(),
            },
        )
        .map_err(|e| script_error("E051", "bindings", &e))?;

        let source = std::fs::read_to_string(main).map_err(|e| {
            EngineError::new(
                "E050",
                format!("não consegui ler {}: {e}", main.display()),
                "o projeto precisa de um main.luau",
            )
        })?;
        let strict = format!("--!strict\n{source}");
        lua.load(&strict)
            .set_name("main.luau")
            .exec()
            .map_err(|e| script_error("E050", "main.luau", &e))?;

        let budget = Arc::new(AtomicU64::new(0));
        {
            let budget = budget.clone();
            lua.set_interrupt(move |_| {
                if budget.fetch_add(1, Ordering::Relaxed) > INTERRUPT_BUDGET {
                    return Err(mlua::Error::external(
                        "script excedeu o orçamento de instruções por frame",
                    ));
                }
                Ok(VmState::Continue)
            });
        }

        Ok(Self {
            lua,
            root: main.parent().unwrap_or(Path::new(".")).to_path_buf(),
            world,
            rng,
            commands,
            registry,
            input,
            bus,
            pending_scene,
            last_error,
            budget,
            in_draw,
            current,
            juice,
            audio,
            memory_limit,
            modules: RefCell::new(HashMap::new()),
            instances: RefCell::new(std::collections::BTreeMap::new()),
        })
    }

    /// Schema/type divergence check (ENG-05-03-S03): confirms the installed
    /// Luau bindings expose exactly the expected module/global function.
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
