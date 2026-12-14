//! VM Luau (ENGINE_VISION2 §2.5/§4.9): sandbox, callbacks
//! `load()/update(dt)/draw()`, controladores por entidade, mensagens/eventos
//! com entrega no próximo tick e orçamento por interrupção.
//!
//! Estado compartilhado via `Arc<Mutex<...>>`: o `app` é o dono dos dados e
//! o Luau só os enxerga através dos bindings (§3.6-A). Sem `io`/`os`/rede.

mod bind_ent;
mod bind_game;
mod bind_gfx;
mod bindings;
mod controllers;
mod deliver;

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

use controllers::Instance;

/// Orçamento por frame: número máximo de interrupções da VM por callback
/// (§4.9: script lento não trava o loop; loop infinito interrompe aqui).
const INTERRUPT_BUDGET: u64 = 10_000_000;

pub struct ScriptHost {
    lua: Lua,
    root: PathBuf,
    world: Arc<Mutex<World>>,
    bus: Arc<Mutex<GameBus>>,
    pending_scene: Arc<Mutex<Option<String>>>,
    last_error: Arc<Mutex<Option<EngineError>>>,
    budget: Arc<AtomicU64>,
    in_draw: Arc<AtomicBool>,
    current: Rc<Cell<Option<u64>>>,
    modules: RefCell<HashMap<String, mlua::Table>>,
    instances: RefCell<std::collections::BTreeMap<u32, Instance>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Callback {
    Load,
    Update,
    Draw,
}

impl Callback {
    fn name(self) -> &'static str {
        match self {
            Self::Load => "load",
            Self::Update => "update",
            Self::Draw => "draw",
        }
    }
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
    ) -> Result<Self, EngineError> {
        let lua = Lua::new();
        lua.sandbox(true)
            .map_err(|e| EngineError::new("E050", format!("sandbox: {e}"), "erro interno"))?;
        let last_error = Arc::new(Mutex::new(None));
        let pending_scene: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let current: Rc<Cell<Option<u64>>> = Rc::new(Cell::new(None));
        bindings::install(
            &lua,
            bindings::Shared {
                world: world.clone(),
                rng,
                commands,
                registry,
                input,
                last_error: last_error.clone(),
                in_draw: in_draw.clone(),
                bus: bus.clone(),
                pending_scene: pending_scene.clone(),
                current: current.clone(),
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
            bus,
            pending_scene,
            last_error,
            budget,
            in_draw,
            current,
            modules: RefCell::new(HashMap::new()),
            instances: RefCell::new(std::collections::BTreeMap::new()),
        })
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

    /// Converte erro de VM em EngineError; erro de binding mantém o código.
    pub(crate) fn take_error(&self, file: &str, e: mlua::Error) -> EngineError {
        if let Some(mut err) = self.last_error.lock().expect("poisoned").take() {
            if err.line == 0 {
                err.line = source_line(&format!("{e}"));
            }
            let line = err.line;
            return err.at(file, line);
        }
        let msg = format!("{e}");
        let first = msg.lines().next().unwrap_or(&msg);
        EngineError::new(
            "E050",
            format!("erro de script: {first}"),
            "corrija o erro apontado no main.luau e rode engine run de novo",
        )
        .at(file, source_line(&msg))
    }
}

fn script_error(code: &'static str, file: &str, e: &mlua::Error) -> EngineError {
    EngineError::new(
        code,
        format!("{e}"),
        "corrija o erro apontado e rode engine check",
    )
    .at(file, source_line(&format!("{e}")))
}

/// Linha do código-fonte a partir da mensagem do mlua (`...main.luau:3: ...`).
fn source_line(msg: &str) -> usize {
    let bytes = msg.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b':' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end > start
                && bytes.get(end) == Some(&b':')
                && let Ok(line) = msg[start..end].parse::<usize>()
            {
                // Uma linha é descontada pelo `--!strict` injetado.
                return line.saturating_sub(1);
            }
        }
        i += 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::source_line;

    #[test]
    fn source_line_skips_injected_strict_prefix() {
        assert_eq!(source_line("[string \"main.luau\"]:3: boom"), 2);
        assert_eq!(source_line("main.luau:2: boom"), 1);
    }

    #[test]
    fn source_line_without_position_is_zero() {
        assert_eq!(source_line("erro sem linha"), 0);
        assert_eq!(source_line("main.luau:1: --!strict"), 0);
    }
}
