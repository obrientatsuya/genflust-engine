//! `snd.play` (ENGINE_VISION2 §9 fase 6): áudio opcional atrás de `AudioSink`.
//! Sem `features = ["audio"]`, responde E146 com correção.

use api::AudioSink;
use mlua::{Lua, Result, Table};

use crate::bindings::Shared;

pub(crate) fn table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let snd = lua.create_table()?;
    let s = shared.clone();
    snd.set(
        "play",
        lua.create_function(move |_, (name, volume): (String, Option<f32>)| {
            s.guard_draw("snd.play")?;
            let mixer = s.audio.clone().ok_or_else(|| {
                s.fail(api::EngineError::new(
                    "E146",
                    "snd.play exige a capacidade audio",
                    "adicione features = [\"audio\"] no engine.toml",
                ))
            })?;
            mixer
                .lock()
                .expect("poisoned")
                .play(&name, volume.unwrap_or(1.0))
                .map_err(|e| s.fail(e))
        })?,
    )?;
    Ok(snd)
}
