//! `snd.play` (ENGINE_VISION2 §9 fase 6): áudio opcional atrás de `AudioSink`.
//! Sem `features = ["audio"]`, responde E146 com correção.

use mlua::{Lua, Result, Table};

use crate::bindings::Shared;

pub(crate) fn table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let snd = lua.create_table()?;
    let s = shared.clone();
    snd.set(
        "play",
        lua.create_function(
            move |_, (name, volume, channel): (String, Option<f32>, Option<String>)| {
                s.guard_draw("snd.play")?;
                let mixer = require_audio(&s, "snd.play")?;
                mixer
                    .lock()
                    .expect("poisoned")
                    .play_in(
                        channel.as_deref().unwrap_or("sfx"),
                        &name,
                        volume.unwrap_or(1.0),
                    )
                    .map_err(|e| s.fail(e))
            },
        )?,
    )?;
    let s = shared.clone();
    snd.set(
        "play_source",
        lua.create_function(move |_, raw: u64| {
            s.guard_draw("snd.play_source")?;
            let mixer = require_audio(&s, "snd.play_source")?;
            let source = {
                let world = s.world.lock().expect("poisoned");
                world
                    .audio_source(ecs::EntityId::from_raw(raw))
                    .cloned()
                    .map_err(|e| {
                        s.fail(api::EngineError::new(
                            "E013",
                            format!("entidade {raw} não tem AudioSource ({e:?})"),
                            "declare [entities.components.audio_source] com sound/volume/channel",
                        ))
                    })?
            };
            mixer
                .lock()
                .expect("poisoned")
                .play_in(&source.channel, &source.sound, source.volume)
                .map_err(|e| s.fail(e))
        })?,
    )?;
    Ok(snd)
}

fn require_audio(
    s: &crate::bindings::Shared,
    what: &str,
) -> Result<std::sync::Arc<std::sync::Mutex<audio::Mixer>>> {
    s.audio.clone().ok_or_else(|| {
        s.fail(api::EngineError::new(
            "E146",
            format!("{what} exige a capacidade audio"),
            "adicione features = [\"audio\"] no engine.toml",
        ))
    })
}
