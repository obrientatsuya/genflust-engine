//! `msg`, `evt`, `scene` e `phys` (§3.2/§3.9): a simulação enfileira,
//! entrega no próximo tick, e nunca executa callback recursivo.

use std::collections::BTreeMap;

use api::EngineError;
use core::Payload;
use ecs::EntityId;
use mlua::{Lua, Result, Table, Value};

use crate::bindings::{Shared, prop};

fn payload(s: &Shared, table: Option<Table>) -> Result<Payload> {
    let mut out = BTreeMap::new();
    let Some(table) = table else {
        return Ok(out);
    };
    for pair in table.pairs::<Value, Value>() {
        let (key, value) = pair?;
        let Value::String(key) = key else {
            return Err(s.fail(invalid("chave de payload precisa ser texto")));
        };
        let key = key.to_str()?.to_string();
        let Some(value) = prop(&value) else {
            return Err(s.fail(invalid("valor de payload precisa ser escalar")));
        };
        out.insert(key, value);
    }
    Ok(out)
}

pub(crate) fn msg_table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let table = lua.create_table()?;
    let s = shared.clone();
    table.set(
        "send",
        lua.create_function(
            move |_, (target, name, body): (u64, String, Option<Table>)| {
                s.guard_draw("msg.send")?;
                let payload = payload(&s, body)?;
                let target = EntityId::from_raw(target);
                s.bus
                    .lock()
                    .expect("poisoned")
                    .send(target, s.origin(), &name, payload)
                    .map_err(|e| s.fail(e))
            },
        )?,
    )?;
    Ok(table)
}

pub(crate) fn evt_table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let table = lua.create_table()?;
    let s = shared.clone();
    table.set(
        "emit",
        lua.create_function(move |_, (name, body): (String, Option<Table>)| {
            s.guard_draw("evt.emit")?;
            let payload = payload(&s, body)?;
            s.bus
                .lock()
                .expect("poisoned")
                .emit(s.origin(), &name, payload)
                .map_err(|e| s.fail(e))
        })?,
    )?;
    Ok(table)
}

pub(crate) fn scene_table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let table = lua.create_table()?;
    let s = shared.clone();
    table.set(
        "load",
        lua.create_function(move |_, name: String| {
            s.guard_draw("scene.load")?;
            let mut pending = s.pending_scene.lock().expect("poisoned");
            if let Some(current) = pending.as_ref()
                && current != &name
            {
                return Err(s.fail(EngineError::new(
                    "E037",
                    format!("duas trocas de cena no mesmo tick: {current} e {name}"),
                    "envie apenas uma scene.load por tick",
                )));
            }
            *pending = Some(name);
            Ok(())
        })?,
    )?;
    let s = shared.clone();
    table.set(
        "set",
        lua.create_function(move |_, (key, value): (String, Value)| {
            s.guard_draw("scene.set")?;
            let Some(value) = prop(&value) else {
                return Err(s.fail(invalid("estado de sessão precisa ser escalar")));
            };
            s.world.lock().expect("poisoned").session_set(&key, value);
            Ok(())
        })?,
    )?;
    let s = shared.clone();
    table.set(
        "get",
        lua.create_function(move |lua, key: String| {
            let world = s.world.lock().expect("poisoned");
            match world.session_get(&key) {
                Some(value) => crate::bindings::lua_value(lua, value),
                None => Ok(Value::Nil),
            }
        })?,
    )?;
    Ok(table)
}

pub(crate) fn phys_table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let table = lua.create_table()?;
    let s = shared.clone();
    table.set(
        "overlap",
        lua.create_function(move |_, (a, b): (u64, u64)| {
            let world = s.world.lock().expect("poisoned");
            Ok(physics::overlaps_entities(
                &world,
                EntityId::from_raw(a),
                EntityId::from_raw(b),
            ))
        })?,
    )?;
    let s = shared.clone();
    table.set(
        "sweep",
        lua.create_function(move |_, (raw, dx, dy): (u64, f64, f64)| {
            let dx = s.fixed(dx, "phys.sweep dx")?;
            let dy = s.fixed(dy, "phys.sweep dy")?;
            let world = s.world.lock().expect("poisoned");
            Ok(physics::can_sweep(&world, EntityId::from_raw(raw), dx, dy))
        })?,
    )?;
    let s = shared.clone();
    table.set(
        "raycast",
        lua.create_function(
            move |lua, (x, y, dx, dy, max_dist): (f64, f64, f64, f64, f64)| {
                let x = s.fixed(x, "phys.raycast x")?;
                let y = s.fixed(y, "phys.raycast y")?;
                let dx = s.fixed(dx, "phys.raycast dx")?;
                let dy = s.fixed(dy, "phys.raycast dy")?;
                let max = s.fixed(max_dist, "phys.raycast max_dist")?;
                let world = s.world.lock().expect("poisoned");
                let hits = physics::raycast_all(&world, x, y, dx, dy, max);
                let out = lua.create_table()?;
                for (i, hit) in hits.iter().enumerate() {
                    out.set(i + 1, hit.entity.raw())?;
                }
                Ok(out)
            },
        )?,
    )?;
    let s = shared.clone();
    table.set(
        "tile_solid",
        lua.create_function(move |_, (map, x, y): (String, f64, f64)| {
            let x = s.fixed(x, "phys.tile_solid x")?.to_int();
            let y = s.fixed(y, "phys.tile_solid y")?.to_int();
            let registry = s.registry.lock().expect("poisoned");
            Ok(registry.tile_solid(&map, x, y))
        })?,
    )?;
    Ok(table)
}

fn invalid(msg: &str) -> EngineError {
    EngineError::new(
        "E020",
        msg,
        "use um mapa curto de valores escalares (número, texto, boolean)",
    )
}

/// Converte o payload de um envelope para uma tabela Luau.
pub(crate) fn payload_lua(lua: &Lua, payload: &Payload) -> Result<Table> {
    let table = lua.create_table()?;
    for (key, value) in payload {
        table.set(key.as_str(), crate::bindings::lua_value(lua, value)?)?;
    }
    Ok(table)
}
