//! `ent.*`: identidade, componentes e relações (§3.7/§3.10). Nenhum
//! armazenamento interno é exposto: handles crus entram/saem validados.

use mlua::{Lua, Result, Table, Value};

use ecs::{ControllerConfig, EntityId, Lifecycle, Transform};

use crate::bindings::{Shared, lua_value, prop};

pub(crate) fn table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let ent = lua.create_table()?;
    let s = shared.clone();
    ent.set(
        "new",
        lua.create_function(move |_, (tag, x, y): (String, Option<f32>, Option<f32>)| {
            s.guard_draw("ent.new")?;
            let x = x.map(|v| s.fixed(f64::from(v), "ent.new x")).transpose()?;
            let y = y.map(|v| s.fixed(f64::from(v), "ent.new y")).transpose()?;
            Ok(s.world.lock().expect("poisoned").spawn(tag, x, y).raw())
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "spawn",
        lua.create_function(
            move |_, (preset, x, y): (String, Option<f32>, Option<f32>)| {
                s.guard_draw("ent.spawn")?;
                let x = x
                    .map(|v| s.fixed(f64::from(v), "ent.spawn x"))
                    .transpose()?;
                let y = y
                    .map(|v| s.fixed(f64::from(v), "ent.spawn y"))
                    .transpose()?;
                let mut world = s.world.lock().expect("poisoned");
                let id = world.spawn(preset.clone(), x, y);
                if let Some(p) = core::presets::preset(&preset) {
                    if world.transform(id).is_err()
                        && let Some((tx, ty)) = p.transform
                    {
                        let _ = world.add_transform(id, Transform { x: tx, y: ty });
                    }
                    if let Some(asset) = p.sprite {
                        let _ = world.add_sprite(
                            id,
                            ecs::Sprite {
                                asset: asset.into(),
                            },
                        );
                    }
                    if let Some((w, h, solid)) = p.collider {
                        let _ = world.add_collider(id, ecs::Collider { w, h, solid });
                    }
                    for (key, value) in p.props {
                        world.set_prop(id, key, ecs::PropValue::Float(*value));
                    }
                    if let Some(module) = p.controller {
                        world.set_controller(
                            id,
                            ControllerConfig {
                                module: module.into(),
                                events: p.events.iter().map(|s| s.to_string()).collect(),
                            },
                        );
                    }
                }
                Ok(id.raw())
            },
        )?,
    )?;
    let s = shared.clone();
    ent.set(
        "each",
        lua.create_function(move |lua, tag: String| {
            let world = s.world.lock().expect("poisoned");
            let table = lua.create_table()?;
            for (i, e) in world.by_tag(&tag).into_iter().enumerate() {
                table.set(i + 1, e.raw())?;
            }
            Ok(table)
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "kill",
        lua.create_function(move |_, raw: u64| {
            s.guard_draw("ent.kill")?;
            s.with_entity(raw, |world, id| world.kill(id))
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "pos",
        lua.create_function(move |_, raw: u64| {
            s.with_entity(raw, |world, id| world.pos(id))
                .map(|(x, y)| (x.to_f32(), y.to_f32()))
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "set_vel",
        lua.create_function(move |_, (raw, vx, vy): (u64, f32, f32)| {
            s.guard_draw("ent.set_vel")?;
            let vx = s.fixed(f64::from(vx), "ent.set_vel vx")?;
            let vy = s.fixed(f64::from(vy), "ent.set_vel vy")?;
            s.with_entity(raw, |world, id| world.set_velocity(id, vx, vy))
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "set_pos",
        lua.create_function(move |_, (raw, x, y): (u64, f32, f32)| {
            s.guard_draw("ent.set_pos")?;
            let x = s.fixed(f64::from(x), "ent.set_pos x")?;
            let y = s.fixed(f64::from(y), "ent.set_pos y")?;
            s.with_entity(raw, |world, id| world.set_transform(id, Transform { x, y }))
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "get",
        lua.create_function(move |lua, (raw, key): (u64, String)| {
            let world = s.world.lock().expect("poisoned");
            let id = EntityId::from_raw(raw);
            let value = world
                .props(id)
                .ok()
                .and_then(|p| p.get(&key).cloned())
                .map(|v| lua_value(lua, &v))
                .transpose()?;
            Ok(value.unwrap_or(Value::Nil))
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "set",
        lua.create_function(move |_, (raw, key, value): (u64, String, Value)| {
            s.guard_draw("ent.set")?;
            let Some(value) = prop(&value) else {
                return Err(s.fail(api::EngineError::new(
                    "E020",
                    "estado de controlador precisa ser escalar",
                    "use número, texto, boolean; tabela/função não é serializável",
                )));
            };
            s.with_entity(raw, move |world, id| {
                world.set_prop(id, &key, value);
                Ok(())
            })
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "props",
        lua.create_function(move |lua, raw: u64| {
            let world = s.world.lock().expect("poisoned");
            let id = EntityId::from_raw(raw);
            let table = lua.create_table()?;
            if let Ok(props) = world.props(id) {
                for (key, value) in &props.0 {
                    table.set(key.as_str(), lua_value(lua, value)?)?;
                }
            }
            Ok(table)
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "has",
        lua.create_function(move |_, (raw, component): (u64, String)| {
            let world = s.world.lock().expect("poisoned");
            let id = EntityId::from_raw(raw);
            let present = match component.as_str() {
                "transform" => world.transform(id).is_ok(),
                "sprite" => world.sprite(id).is_ok(),
                "velocity" => world.velocity(id).is_ok(),
                "collider" => world.collider(id).is_ok(),
                "controller" => world.controller(id).is_some(),
                "audio_source" => world.audio_source(id).is_ok(),
                _ => false,
            };
            Ok(present)
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "alive",
        lua.create_function(move |_, raw: u64| {
            let world = s.world.lock().expect("poisoned");
            let id = EntityId::from_raw(raw);
            Ok(matches!(world.lifecycle(id), Ok(Lifecycle::Active)))
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "attach",
        lua.create_function(
            move |_, (child, parent, socket, options): (u64, u64, Option<String>, Option<Table>)| {
                s.guard_draw("ent.attach")?;
                let align = options
                    .and_then(|t| t.get::<bool>("align").ok())
                    .unwrap_or(false);
                let c = EntityId::from_raw(child);
                s.with_entity(child, |world, _| {
                    world.attach(c, EntityId::from_raw(parent), socket.as_deref(), align)
                })
            },
        )?,
    )?;
    let s = shared.clone();
    ent.set(
        "detach",
        lua.create_function(move |_, raw: u64| {
            s.guard_draw("ent.detach")?;
            s.with_entity(raw, |world, id| world.detach(id))
        })?,
    )?;
    let s = shared.clone();
    ent.set(
        "controller",
        lua.create_function(
            move |_, (raw, module, events): (u64, String, Option<Vec<String>>)| {
                s.guard_draw("ent.controller")?;
                s.with_entity(raw, |world, id| {
                    world.set_controller(
                        id,
                        ControllerConfig {
                            module,
                            events: events.unwrap_or_default(),
                        },
                    );
                    Ok(())
                })
            },
        )?,
    )?;
    Ok(ent)
}
