//! `engine edit sprite <nome>` (ENGINE_VISION2 §6 / ENG-07-01-S03): shell
//! opcional de pixel art. Sem a feature `editor` responde E150 com correção;
//! com a feature valida o projeto/asset antes de abrir a janela GPUI.

use std::path::Path;

use api::EngineError;

pub(crate) fn run(
    root: &Path,
    action: Option<&str>,
    name: Option<&str>,
    size: Option<&str>,
    import: Option<&Path>,
    frames: u32,
) -> Result<i32, EngineError> {
    let action = action.unwrap_or("");
    match action {
        "sprite" => edit_sprite_cmd(root, name.unwrap_or(""), size, import, frames),
        "scene" => {
            if size.is_some() || import.is_some() {
                return Err(EngineError::new(
                    "E110",
                    "--size/--import are only valid with engine edit sprite <name>",
                    "use engine edit scene <name> without import flags",
                ));
            }
            edit_scene(root, name.unwrap_or(""))
        }
        "vfx" => {
            if size.is_some() || import.is_some() {
                return Err(EngineError::new(
                    "E110",
                    "--size/--import are only valid with engine edit sprite <name>",
                    "use engine edit vfx <name> without import flags",
                ));
            }
            edit_vfx(root, name.unwrap_or(""))
        }
        other => Err(EngineError::new(
            "E150",
            format!("invalid editor target: {other}"),
            "use engine edit sprite <name>, engine edit vfx <name> or engine edit scene <name>",
        )),
    }
}

#[cfg(feature = "editor")]
fn parse_size(text: &str) -> Result<(u32, u32), EngineError> {
    let lower = text.to_ascii_lowercase();
    let split = lower
        .split_once('x')
        .or_else(|| lower.split_once(','))
        .ok_or_else(|| {
            EngineError::new(
                "E153",
                format!("invalid size: {text}"),
                "use WxH, e.g. --size 32x32",
            )
        })?;
    let width = split.0.trim().parse::<u32>().map_err(|_| size_err(text))?;
    let height = split.1.trim().parse::<u32>().map_err(|_| size_err(text))?;
    Ok((width, height))
}

#[cfg(feature = "editor")]
fn size_err(text: &str) -> EngineError {
    EngineError::new(
        "E153",
        format!("invalid size: {text}"),
        "use positive integers like 16x16 or 320x180",
    )
}

#[cfg(feature = "editor")]
fn edit_sprite_cmd(
    root: &Path,
    name: &str,
    size: Option<&str>,
    import: Option<&Path>,
    frames: u32,
) -> Result<i32, EngineError> {
    if let Some(source) = import {
        let summary = editor_gpui::import_sprite(root, name, source, frames)?;
        println!(
            "sprite: imported {name} {}x{} {} frame(s) (+{} color(s))",
            summary.width, summary.height, summary.frames, summary.added_colors
        );
        return Ok(0);
    }
    if let Some(size_text) = size {
        let (width, height) = parse_size(size_text)?;
        editor_gpui::create_sprite(root, name, width, height, frames)?;
        println!("sprite: created {name} {width}x{height} {frames} frame(s)");
        return Ok(0);
    }
    edit_sprite(root, name)
}

#[cfg(not(feature = "editor"))]
fn edit_sprite_cmd(
    root: &Path,
    name: &str,
    size: Option<&str>,
    import: Option<&Path>,
    frames: u32,
) -> Result<i32, EngineError> {
    let _ = (size, import, frames);
    edit_sprite(root, name)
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

#[cfg(feature = "editor")]
fn edit_scene(root: &Path, name: &str) -> Result<i32, EngineError> {
    editor_gpui::run_scene_shell(root, name)?;
    Ok(0)
}

#[cfg(not(feature = "editor"))]
fn edit_scene(root: &Path, name: &str) -> Result<i32, EngineError> {
    let _ = (root, name);
    Err(EngineError::new(
        "E150",
        "engine built without the editor (feature `editor`)",
        "run cargo run -p app --features editor -- edit scene <name>",
    ))
}
