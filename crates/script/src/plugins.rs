//! Plugins Luau em sandbox (§3.5/ENG-04-10): código do plugin roda em VM
//! separada; acesso a arquivos é mediado por `project.read` conforme a
//! permissão `fs = none|project` do manifest. Sem io/os/rede.

use std::path::{Path, PathBuf};

use api::EngineError;
use mlua::{Lua, Value as LuaValue, VmState};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::ScriptHost;

pub(crate) fn run(
    host: &ScriptHost,
    entry: &Path,
    plugin_name: &str,
    allow_project_fs: bool,
) -> Result<(), EngineError> {
    let source = std::fs::read_to_string(entry).map_err(|e| {
        plugin_err(
            plugin_name,
            "E091",
            format!("nao consegui ler {}: {e}", entry.display()),
        )
    })?;
    let mut bytes = Vec::with_capacity(source.len() + 10);
    bytes.extend_from_slice(b"--!strict\n");
    bytes.extend_from_slice(source.as_bytes());
    let chunk = crate::Chunk {
        bytes,
        binary: false,
    };
    let name = entry.display().to_string();
    run_chunk(host, chunk, &name, plugin_name, allow_project_fs)
}

pub(crate) fn run_chunk(
    host: &ScriptHost,
    chunk: crate::Chunk,
    chunk_name: &str,
    plugin_name: &str,
    allow_project_fs: bool,
) -> Result<(), EngineError> {
    let lua = Lua::new();
    lua.sandbox(true)
        .map_err(|e| plugin_err(plugin_name, "E090", format!("sandbox: {e}")))?;
    let last_error = Arc::new(Mutex::new(None));
    let current = Rc::new(std::cell::Cell::new(None));
    let in_draw = Arc::new(std::sync::atomic::AtomicBool::new(false));
    crate::bindings::install(
        &lua,
        crate::bindings::Shared {
            world: host.world.clone(),
            rng: host.rng.clone(),
            commands: host.commands.clone(),
            registry: host.registry.clone(),
            input: host.input.clone(),
            last_error,
            in_draw,
            bus: host.bus.clone(),
            pending_scene: host.pending_scene.clone(),
            current,
            juice: host.juice.clone(),
            audio: host.audio.clone(),
        },
    )
    .map_err(|e| plugin_err(plugin_name, "E090", format!("bindings do plugin: {e}")))?;
    let project_root = host.root.clone();
    install_project(&lua, project_root, allow_project_fs, plugin_name)?;
    let budget = Arc::new(AtomicU64::new(0));
    {
        let budget = budget.clone();
        lua.set_interrupt(move |_| {
            if budget.fetch_add(1, Ordering::Relaxed) > 1_000_000 {
                return Err(mlua::Error::external(
                    "plugin excedeu o orcamento de instrucoes",
                ));
            }
            Ok(VmState::Continue)
        });
    }
    let mode = if chunk.binary {
        mlua::ChunkMode::Binary
    } else {
        mlua::ChunkMode::Text
    };
    lua.load(chunk.bytes.as_slice())
        .set_mode(mode)
        .set_name(chunk_name.to_string())
        .exec()
        .map_err(|e| {
            let msg = format!("{e}");
            let first = msg.lines().next().unwrap_or(&msg);
            plugin_err(
                plugin_name,
                "E092",
                format!("falha ao carregar plugin {plugin_name}: {first}"),
            )
        })?;
    Ok(())
}

fn install_project(lua: &Lua, root: PathBuf, allow: bool, plugin: &str) -> Result<(), EngineError> {
    let project = lua
        .create_table()
        .map_err(|e| plugin_err(plugin, "E090", format!("tabela project: {e}")))?;
    let pname = plugin.to_string();
    let read_fn = lua
        .create_function(move |lua, rel: String| -> mlua::Result<LuaValue> {
            if !allow {
                return Err(mlua::Error::external(
                    "E093: plugin sem permissão de arquivos (fs = none)",
                ));
            }
            let rel_path = Path::new(&rel);
            if rel_path.is_absolute()
                || rel_path
                    .components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                return Err(mlua::Error::external(
                    "E023: caminho fora do projeto no plugin",
                ));
            }
            let path = root.join(rel_path);
            let text = std::fs::read_to_string(&path).map_err(|e| {
                mlua::Error::external(format!("E091: plugin {pname} não leu {}: {e}", rel))
            })?;
            Ok(LuaValue::String(lua.create_string(&text)?))
        })
        .map_err(|e| plugin_err(plugin, "E090", format!("project.read: {e}")))?;
    project
        .set("read", read_fn)
        .map_err(|e| plugin_err(plugin, "E090", format!("project.read: {e}")))?;
    lua.globals()
        .set("project", project)
        .map_err(|e| plugin_err(plugin, "E090", format!("global project: {e}")))?;
    let _ = lua.globals().set("plugin_name", plugin);
    Ok(())
}

fn plugin_err(plugin: &str, code: &'static str, msg: String) -> EngineError {
    EngineError::new(
        code,
        msg,
        format!("corrija o manifest/código do plugin {plugin} em plugins/{plugin}/ ou desative-o"),
    )
    .at(format!("plugins/{plugin}"), 0)
}
