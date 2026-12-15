//! Gravação de repro do playtest (`out/playtest.toon`) separada para manter R1.
use std::path::Path;

use api::EngineError;
use input::InputEvent;

pub(crate) fn save_repro(
    root: &Path,
    seed: u64,
    events: &[InputEvent],
    frames: u64,
    hash: u64,
) -> Result<Option<String>, EngineError> {
    let events: Vec<InputEvent> = events
        .iter()
        .filter(|e| e.frame < frames)
        .cloned()
        .collect();
    save_repro_exact(root, seed, &events, frames, hash)
}

pub(crate) fn save_repro_exact(
    root: &Path,
    seed: u64,
    events: &[InputEvent],
    frames: u64,
    hash: u64,
) -> Result<Option<String>, EngineError> {
    let frames = frames.max(1);
    let events: Vec<InputEvent> = events
        .iter()
        .filter(|e| e.frame < frames)
        .cloned()
        .collect();
    let text = crate::replay_format::encode(seed, frames, hash, &events)?;
    let path = root.join("out").join("playtest.toon");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            EngineError::new(
                "E108",
                format!("não consegui criar out/: {e}"),
                "verifique permissões do projeto",
            )
        })?;
    }
    std::fs::write(&path, text).map_err(|e| {
        EngineError::new(
            "E108",
            format!("não consegui gravar {}: {e}", path.display()),
            "verifique permissões de out/",
        )
    })?;
    Ok(Some("out/playtest.toon".to_string()))
}
