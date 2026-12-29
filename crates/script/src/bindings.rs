//! Bindings Luau (ENGINE_VISION2 §5): `gfx.*`, `ent.*`, `msg`, `evt`,
//! `scene`, `phys`, `input` e `rnd`.
//!
//! Instalados uma vez. Toda validação/conversão de erro passa por helpers;
//! erros carregam `code`/`msg` (R13) e a guarda R9 bloqueia mutação em `draw()`.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use api::{Command, EngineError};
use assets::Registry;
use core::math::Fixed;
use core::{GameBus, Rng};
use ecs::{ComponentError, EntityId, PropValue, World};
use input::InputState;
use mlua::{Lua, Result};

/// Estado compartilhado; clonável para os closures 'static do mlua.
#[derive(Clone)]
pub(crate) struct Shared {
    pub(crate) world: Arc<Mutex<World>>,
    pub(crate) rng: Arc<Mutex<Rng>>,
    pub(crate) commands: Arc<Mutex<Vec<Command>>>,
    pub(crate) registry: Arc<Mutex<Registry>>,
    pub(crate) input: Arc<Mutex<InputState>>,
    pub(crate) last_error: Arc<Mutex<Option<EngineError>>>,
    pub(crate) in_draw: Arc<AtomicBool>,
    pub(crate) bus: Arc<Mutex<GameBus>>,
    pub(crate) pending_scene: Arc<Mutex<Option<String>>>,
    /// Controlador executando agora (origem causal de mensagens/eventos).
    pub(crate) current: Rc<Cell<Option<u64>>>,
    /// Capacidades opcionais ativas no projeto (fase 6).
    pub(crate) juice: Option<Arc<Mutex<juice::Juice>>>,
    pub(crate) audio: Option<Arc<Mutex<audio::Mixer>>>,
}

impl Shared {
    /// Emite um comando de desenho (fila por frame).
    pub(crate) fn push(&self, cmd: Command) -> mlua::Result<()> {
        self.commands.lock().expect("poisoned").push(cmd);
        Ok(())
    }

    /// Registra o erro estruturado e devolve o erro de VM correspondente.
    pub(crate) fn fail(&self, err: EngineError) -> mlua::Error {
        *self.last_error.lock().expect("poisoned") = Some(err.clone());
        mlua::Error::external(err.msg)
    }

    /// Guarda R9: mutação de mundo/simulação é proibida em `draw()`.
    pub(crate) fn guard_draw(&self, what: &str) -> mlua::Result<()> {
        if self.in_draw.load(Ordering::Relaxed) {
            return Err(self.fail(EngineError::new(
                "E016",
                format!("{what} em draw() alteraria simulação"),
                "mova para update()/load()",
            )));
        }
        Ok(())
    }

    /// Converte número Luau (f64) na borda para Q16.16 do núcleo.
    pub(crate) fn fixed(&self, value: f64, what: &str) -> mlua::Result<Fixed> {
        Fixed::from_f64(value).map_err(|e| {
            self.fail(EngineError::new(
                "E020",
                format!("{what}: número inválido para Q16.16 ({e:?})"),
                "use um número finito dentro de ±32768",
            ))
        })
    }

    /// Acesso ao mundo com handle convertido e erro estruturado (R10/R13).
    pub(crate) fn with_entity<R>(
        &self,
        raw: u64,
        f: impl FnOnce(&mut World, EntityId) -> std::result::Result<R, ComponentError>,
    ) -> mlua::Result<R> {
        let mut world = self.world.lock().expect("poisoned");
        let id = EntityId::from_raw(raw);
        f(&mut world, id).map_err(|e| self.fail(ecs::to_engine_error(e, id)))
    }

    pub(crate) fn origin(&self) -> Option<EntityId> {
        self.current.get().map(EntityId::from_raw)
    }
}

pub(crate) fn install(lua: &Lua, shared: Shared) -> Result<()> {
    let rng = shared.rng.clone();
    let globals = lua.globals();
    globals.set("ent", crate::bind_ent::table(lua, &shared)?)?;
    globals.set("gfx", crate::bind_gfx::table(lua, &shared)?)?;
    globals.set("input", input_table(lua, &shared)?)?;
    globals.set("msg", crate::bind_game::msg_table(lua, &shared)?)?;
    globals.set("evt", crate::bind_game::evt_table(lua, &shared)?)?;
    globals.set("scene", crate::bind_game::scene_table(lua, &shared)?)?;
    globals.set("phys", crate::bind_game::phys_table(lua, &shared)?)?;
    globals.set("juice", crate::bind_juice::table(lua, &shared)?)?;
    globals.set("snd", crate::bind_audio::table(lua, &shared)?)?;
    globals.set("nav", crate::bind_nav::table(lua, &shared)?)?;
    globals.set(
        "rnd",
        lua.create_function(move |_, n: u64| Ok(rng.lock().expect("poisoned").below(n.max(1))))?,
    )?;
    Ok(())
}

/// `input`: consultas puras do estado coletado na fronteira do tick.
fn input_table(lua: &Lua, shared: &Shared) -> Result<mlua::Table> {
    let table = lua.create_table()?;
    let s = shared.clone();
    table.set(
        "down",
        lua.create_function(move |_, (key, player): (String, Option<u8>)| {
            Ok(s.input
                .lock()
                .expect("poisoned")
                .down_for(player.unwrap_or(0), &key))
        })?,
    )?;
    let s = shared.clone();
    table.set(
        "pressed",
        lua.create_function(move |_, (key, player): (String, Option<u8>)| {
            Ok(s.input
                .lock()
                .expect("poisoned")
                .pressed_for(player.unwrap_or(0), &key))
        })?,
    )?;
    let s = shared.clone();
    table.set(
        "released",
        lua.create_function(move |_, (key, player): (String, Option<u8>)| {
            Ok(s.input
                .lock()
                .expect("poisoned")
                .released_for(player.unwrap_or(0), &key))
        })?,
    )?;
    let s = shared.clone();
    table.set(
        "axis",
        lua.create_function(move |_, (neg, pos, player): (String, String, Option<u8>)| {
            Ok(s.input
                .lock()
                .expect("poisoned")
                .axis_for(player.unwrap_or(0), &neg, &pos))
        })?,
    )?;
    // Replay/cenários: enfileira uma tecla para a próxima fronteira do tick.
    let s = shared.clone();
    table.set(
        "queue",
        lua.create_function(move |_, (key, down): (String, bool)| {
            s.guard_draw("input.queue")?;
            s.input.lock().expect("poisoned").queue(&key, down);
            Ok(())
        })?,
    )?;
    Ok(table)
}

/// Converte um valor Luau escalar em `PropValue`; tabela/função = E020.
pub(crate) fn prop(value: &mlua::Value) -> Option<PropValue> {
    match value {
        mlua::Value::Boolean(v) => Some(PropValue::Bool(*v)),
        mlua::Value::Integer(v) => Some(PropValue::Int(*v)),
        mlua::Value::Number(v) => Some(PropValue::Float(*v)),
        mlua::Value::String(v) => Some(PropValue::Str(v.to_str().ok()?.to_string())),
        _ => None,
    }
}

/// Converte `PropValue` para um valor Luau escalar.
pub(crate) fn lua_value(lua: &Lua, value: &PropValue) -> Result<mlua::Value> {
    Ok(match value {
        PropValue::Bool(v) => mlua::Value::Boolean(*v),
        PropValue::Int(v) => mlua::Value::Integer(*v),
        PropValue::Float(v) => mlua::Value::Number(*v),
        PropValue::Str(v) => mlua::Value::String(lua.create_string(v)?),
    })
}
