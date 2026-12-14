//! `gfx.*`: só gera comandos de desenho (§3.2); nunca toca no framebuffer.

use api::Command;
use mlua::{Lua, Result, Table};

use crate::bindings::Shared;

fn color(c: i64) -> u8 {
    c.clamp(0, 31) as u8
}

pub(crate) fn table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let gfx = lua.create_table()?;
    let s = shared.clone();
    gfx.set(
        "clear",
        lua.create_function(move |_, c: i64| s.push(Command::Clear { color: color(c) }))?,
    )?;
    let s = shared.clone();
    gfx.set(
        "rect",
        lua.create_function(move |_, (x, y, w, h, c): (i32, i32, i32, i32, i64)| {
            s.push(Command::Rect {
                x,
                y,
                w,
                h,
                color: color(c),
            })
        })?,
    )?;
    let s = shared.clone();
    gfx.set(
        "rectb",
        lua.create_function(move |_, (x, y, w, h, c): (i32, i32, i32, i32, i64)| {
            s.push(Command::RectB {
                x,
                y,
                w,
                h,
                color: color(c),
            })
        })?,
    )?;
    let s = shared.clone();
    gfx.set(
        "spr",
        lua.create_function(
            move |_, (name, x, y, flipx, flipy): (String, i32, i32, Option<bool>, Option<bool>)| {
                let (index, label) = s
                    .registry
                    .lock()
                    .expect("poisoned")
                    .resolve_or_placeholder(&name);
                s.push(Command::Spr {
                    index,
                    x,
                    y,
                    flipx: flipx.unwrap_or(false),
                    flipy: flipy.unwrap_or(false),
                    label,
                })
            },
        )?,
    )?;
    let s = shared.clone();
    gfx.set(
        "text",
        lua.create_function(move |_, (text, x, y, c): (String, i32, i32, i64)| {
            s.push(Command::Text {
                s: text,
                x,
                y,
                color: color(c),
            })
        })?,
    )?;
    let s = shared.clone();
    gfx.set(
        "cam",
        lua.create_function(move |_, (x, y): (i32, i32)| s.push(Command::Cam { x, y }))?,
    )?;
    Ok(gfx)
}
