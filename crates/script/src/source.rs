//! Script chunk sources (ENG-10-01/02): source projects read Luau text;
//! `.pak` projects read precompiled Luau bytecode lazily from the container.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use api::{Command, EngineError};
use assets::Registry;
use core::{GameBus, Rng};
use ecs::World;
use input::InputState;
use mlua::{Lua, VmState};
use pak::Pak;

use crate::errors::script_error;
use crate::{ScriptHost, bindings};

#[derive(Debug, Clone)]
pub struct Chunk {
    pub bytes: Vec<u8>,
    pub binary: bool,
}

/// Minimal chunk provider contract (R2: at most 5 methods).
pub trait ChunkSource: Send + Sync {
    fn chunk(&self, rel: &str) -> Result<Chunk, EngineError>;
    fn exists(&self, rel: &str) -> bool;
    fn kind(&self) -> &'static str;
}

/// Development/source project: reads Luau text from disk.
pub struct DirSource {
    root: PathBuf,
}

impl DirSource {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl ChunkSource for DirSource {
    fn chunk(&self, rel: &str) -> Result<Chunk, EngineError> {
        let mut path = self
            .root
            .join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
        if !path.is_file()
            && let Some(base) = rel.strip_suffix(".luau")
        {
            let alt = self.root.join(format!("{base}.lua"));
            if alt.is_file() {
                path = alt;
            }
        }
        let source = std::fs::read_to_string(&path).map_err(|e| {
            EngineError::new(
                "E050",
                format!("não consegui ler {}: {e}", path.display()),
                format!("crie {rel} ou verifique permissões"),
            )
        })?;
        let mut bytes = Vec::with_capacity(source.len() + 10);
        bytes.extend_from_slice(b"--!strict\n");
        bytes.extend_from_slice(source.as_bytes());
        Ok(Chunk {
            bytes,
            binary: false,
        })
    }

    fn exists(&self, rel: &str) -> bool {
        let path = self
            .root
            .join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
        if path.is_file() {
            return true;
        }
        rel.strip_suffix(".luau")
            .map(|base| self.root.join(format!("{base}.lua")).is_file())
            .unwrap_or(false)
    }

    fn kind(&self) -> &'static str {
        "dir"
    }
}

/// Packaged project: reads verified bytecode chunks lazily from the `.pak`.
pub struct PakSource {
    pak: Arc<Pak>,
}

impl PakSource {
    pub fn new(pak: Arc<Pak>) -> Self {
        Self { pak }
    }
}

impl ChunkSource for PakSource {
    fn chunk(&self, rel: &str) -> Result<Chunk, EngineError> {
        if !self.pak.contains(rel) {
            return Err(EngineError::new(
                "E050",
                format!("script ausente no pak: {rel}"),
                "rode engine build no projeto para regenerar o game.pak",
            ));
        }
        let bytes = self.pak.entry(rel)?.to_vec();
        Ok(Chunk {
            bytes,
            binary: true,
        })
    }

    fn exists(&self, rel: &str) -> bool {
        self.pak.contains(rel)
            || rel
                .strip_suffix(".luau")
                .is_some_and(|base| self.pak.contains(&format!("{base}.lua")))
    }

    fn kind(&self) -> &'static str {
        "pak"
    }
}

impl ScriptHost {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn construct(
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

        let chunk = source.chunk("main.luau").map_err(|e| {
            if e.code == "E050" {
                EngineError::new(
                    "E050",
                    e.msg,
                    "o projeto precisa de um main.luau (ou rode engine build para gerar o game.pak)",
                )
            } else {
                e
            }
        })?;
        let mode = if chunk.binary {
            mlua::ChunkMode::Binary
        } else {
            mlua::ChunkMode::Text
        };
        lua.load(chunk.bytes.as_slice())
            .set_mode(mode)
            .set_name("main.luau")
            .exec()
            .map_err(|e| script_error("E050", "main.luau", &e))?;

        let budget = Arc::new(AtomicU64::new(0));
        {
            let budget = budget.clone();
            lua.set_interrupt(move |_| {
                if budget.fetch_add(1, Ordering::Relaxed) > crate::INTERRUPT_BUDGET {
                    return Err(mlua::Error::external(
                        "script excedeu o orçamento de instruções por frame",
                    ));
                }
                Ok(VmState::Continue)
            });
        }

        Ok(Self {
            lua,
            root,
            source,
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

    /// Runs a packaged/source plugin entry from the chunk source.
    pub fn run_plugin_source(
        &self,
        rel: &str,
        plugin_name: &str,
        allow_project_fs: bool,
    ) -> Result<(), EngineError> {
        let chunk = self.source.chunk(rel).map_err(|e| {
            if e.code == "E050" {
                EngineError::new(
                    "E091",
                    format!("plugin {plugin_name}: {}", e.msg),
                    format!("crie {rel} ou ajuste o manifest"),
                )
            } else {
                e
            }
        })?;
        crate::plugins::run_chunk(self, chunk, rel, plugin_name, allow_project_fs)
    }

    /// Executes a named test scenario from the chunk source (bytecode in a
    /// packaged project, source text in a directory project).
    pub fn exec_named(&self, rel: &str) -> Result<(), EngineError> {
        let chunk = self.source.chunk(rel)?;
        let mode = if chunk.binary {
            mlua::ChunkMode::Binary
        } else {
            mlua::ChunkMode::Text
        };
        let name = rel.to_string();
        self.lua
            .load(chunk.bytes.as_slice())
            .set_mode(mode)
            .set_name(name.clone())
            .exec()
            .map_err(|e| self.take_error(&name, e))
    }
}

/// Compiles Luau source (strict prefix included) to deterministic bytecode.
pub fn compile_chunk(name: &str, source: &str) -> Result<Vec<u8>, EngineError> {
    let strict = format!("--!strict\n{source}");
    mlua::Compiler::new()
        .compile(strict.as_bytes())
        .map_err(|e| {
            EngineError::new(
                "E176",
                format!("não consegui compilar {name} para bytecode: {e}"),
                "corrija a sintaxe e rode engine check antes de engine build",
            )
            .at(name, 0)
        })
}

/// Luau runtime version string (`_VERSION`) for build metadata/compat.
pub fn runtime_version() -> String {
    let lua = Lua::new();
    match lua.globals().get::<mlua::Value>("_VERSION") {
        Ok(mlua::Value::String(s)) => s.to_str().map(|v| v.to_string()).unwrap_or_default(),
        _ => "Luau".to_string(),
    }
}
