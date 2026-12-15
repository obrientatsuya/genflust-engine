//! `engine edit sprite <nome>` (ENGINE_VISION2 §6 / ENG-07-01-S03): shell
//! opcional de pixel art. Sem a feature `editor` responde E150 com correção;
//! com a feature valida o projeto/asset antes de abrir a janela GPUI.

use std::path::Path;

use api::EngineError;

pub(crate) fn run(
    root: &Path,
    action: Option<&str>,
    name: Option<&str>,
) -> Result<i32, EngineError> {
    let action = action.unwrap_or("");
    match action {
        "sprite" => {
            let name = name.unwrap_or("");
            edit_sprite(root, name)
        }
        "vfx" => edit_vfx(root, name.unwrap_or("")),
        other => Err(EngineError::new(
            "E150",
            format!("invalid editor target: {other}"),
            "use engine edit sprite <name> or engine edit vfx <name>",
        )),
    }
}

#[cfg(feature = "editor")]
fn edit_sprite(root: &Path, name: &str) -> Result<i32, EngineError> {
    editor_gpui::run_shell(root, name)?;
    Ok(0)
}

#[cfg(not(feature = "editor"))]
fn edit_sprite(root: &Path, name: &str) -> Result<i32, EngineError> {
    let _ = (root, name);
    Err(EngineError::new(
        "E150",
        "engine built without the editor (feature `editor`)",
        "run cargo run -p app --features editor -- edit sprite <name>",
    ))
}

#[cfg(feature = "editor")]
fn edit_vfx(root: &Path, name: &str) -> Result<i32, EngineError> {
    editor_gpui::run_vfx_shell(root, name)?;
    Ok(0)
}

#[cfg(not(feature = "editor"))]
fn edit_vfx(root: &Path, name: &str) -> Result<i32, EngineError> {
    let _ = (root, name);
    Err(EngineError::new(
        "E150",
        "engine built without the editor (feature `editor`)",
        "run cargo run -p app --features editor -- edit vfx <name>",
    ))
}
