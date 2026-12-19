//! `juice.*` (ENGINE_VISION2 §7.1): efeitos cosméticos opcionais em Rust.
//! Sem `features = ["juice"]`, cada chamada responde E146 com correção.

use mlua::{Lua, Result, Table};

use crate::bindings::Shared;

pub(crate) fn table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let juice = lua.create_table()?;
    let s = shared.clone();
    juice.set(
        "shake",
        lua.create_function(move |_, (amp, t): (f32, f32)| {
            s.guard_draw("juice.shake")?;
            let state = require(&s, "juice.shake")?;
            state.lock().expect("poisoned").shake(amp, t);
            Ok(())
        })?,
    )?;
    let s = shared.clone();
    juice.set(
        "hitstop",
        lua.create_function(move |_, t: f32| {
            s.guard_draw("juice.hitstop")?;
            let state = require(&s, "juice.hitstop")?;
            state.lock().expect("poisoned").hitstop(t);
            Ok(())
        })?,
    )?;
    let s = shared.clone();
    juice.set(
        "tween",
        lua.create_function(
            move |_, (entity, key, to, t, ease): (u64, String, f64, f32, Option<String>)| {
                s.guard_draw("juice.tween")?;
                let state = require(&s, "juice.tween")?;
                state
                    .lock()
                    .expect("poisoned")
                    .tween(entity, &key, to, t, ease.as_deref().unwrap_or("out"))
                    .map_err(|e| s.fail(e))
            },
        )?,
    )?;
    let s = shared.clone();
    juice.set(
        "squash",
        lua.create_function(move |_, (entity, sx, sy): (u64, f32, f32)| {
            s.guard_draw("juice.squash")?;
            let state = require(&s, "juice.squash")?;
            state.lock().expect("poisoned").squash(entity, sx, sy);
            Ok(())
        })?,
    )?;
    let s = shared.clone();
    juice.set(
        "burst",
        lua.create_function(move |_, (x, y, kind, n): (f32, f32, String, u32)| {
            s.guard_draw("juice.burst")?;
            let state = require(&s, "juice.burst")?;
            state.lock().expect("poisoned").burst(x, y, &kind, n);
            Ok(())
        })?,
    )?;
    let s = shared.clone();
    juice.set(
        "fx",
        lua.create_function(move |_, (name, x, y): (String, f32, f32)| {
            s.guard_draw("juice.fx")?;
            let state = require(&s, "juice.fx")?;
            let sounds = {
                let mut juice = state.lock().expect("poisoned");
                juice.fx(&name, x, y).map_err(|e| s.fail(e))?;
                juice.take_sounds()
            };
            if !sounds.is_empty()
                && let Some(mixer) = s.audio.clone()
            {
                let mut mixer = mixer.lock().expect("poisoned");
                for (sound, volume) in sounds {
                    use api::AudioSink;
                    mixer.play(&sound, volume).map_err(|e| s.fail(e))?;
                }
            }
            Ok(())
        })?,
    )?;
    let s = shared.clone();
    juice.set(
        "trail",
        lua.create_function(move |_, (entity, color, t): (u64, f32, f32)| {
            s.guard_draw("juice.trail")?;
            let state = require(&s, "juice.trail")?;
            state
                .lock()
                .expect("poisoned")
                .trail(entity, color.clamp(0.0, 31.0) as u8, t);
            Ok(())
        })?,
    )?;
    let s = shared.clone();
    juice.set(
        "number",
        lua.create_function(
            move |_, (x, y, text, color): (f32, f32, String, Option<f32>)| {
                s.guard_draw("juice.number")?;
                let state = require(&s, "juice.number")?;
                state.lock().expect("poisoned").number(
                    x,
                    y,
                    &text,
                    color.unwrap_or(7.0).clamp(0.0, 31.0) as u8,
                );
                Ok(())
            },
        )?,
    )?;
    Ok(juice)
}

fn require(shared: &Shared, what: &str) -> Result<std::sync::Arc<std::sync::Mutex<juice::Juice>>> {
    shared.juice.clone().ok_or_else(|| {
        shared.fail(api::EngineError::new(
            "E146",
            format!("{what} exige a capacidade juice"),
            "adicione features = [\"juice\"] no engine.toml",
        ))
    })
}
