//! `nav.*`: optional deterministic grid navigation (ENG-06-07).
use mlua::{Lua, Result, Table, Value};

use crate::bindings::Shared;

pub(crate) fn table(lua: &Lua, shared: &Shared) -> Result<Table> {
    let nav = lua.create_table()?;
    let s = shared.clone();
    nav.set(
        "path",
        lua.create_function(
            move |lua,
                  (map, sx, sy, tx, ty, max_nodes): (
                String,
                f64,
                f64,
                f64,
                f64,
                Option<f64>,
            )| {
                let start = (coord(sx, "nav.path sx")?, coord(sy, "nav.path sy")?);
                let goal = (coord(tx, "nav.path tx")?, coord(ty, "nav.path ty")?);
                let budget = budget(max_nodes, &s)?;
                let path = {
                    let registry = s.registry.lock().expect("poisoned");
                    registry
                        .find_path(&map, start, goal, budget)
                        .map_err(|e| s.fail(e))?
                };
                path_table(lua, &path)
            },
        )?,
    )?;
    let s = shared.clone();
    nav.set(
        "path_many",
        lua.create_function(
            move |lua, (map, requests, max_nodes): (String, Table, Option<f64>)| {
                let budget = budget(max_nodes, &s)?;
                let mut parsed = Vec::new();
                for pair in requests.sequence_values::<Table>() {
                    let entry = pair.map_err(|e| s.fail(nav_bad(&format!("{e}"))))?;
                    let sx = entry.get::<f64>("sx").unwrap_or(f64::NAN);
                    let sy = entry.get::<f64>("sy").unwrap_or(f64::NAN);
                    let tx = entry.get::<f64>("tx").unwrap_or(f64::NAN);
                    let ty = entry.get::<f64>("ty").unwrap_or(f64::NAN);
                    let one = |v: f64| coord(v, "nav.path_many request");
                    let start = (one(sx)?, one(sy)?);
                    let goal = (one(tx)?, one(ty)?);
                    parsed.push((start, goal));
                }
                let paths = {
                    let registry = s.registry.lock().expect("poisoned");
                    registry
                        .find_paths(&map, &parsed, budget)
                        .map_err(|e| s.fail(e))?
                };
                let out = lua.create_table()?;
                for (i, path) in paths.iter().enumerate() {
                    out.set(i + 1, path_table(lua, path)?)?;
                }
                Ok(out)
            },
        )?,
    )?;
    Ok(nav)
}

fn coord(value: f64, what: &str) -> Result<i32> {
    if !value.is_finite() || value.fract() != 0.0 || value.abs() > i32::MAX as f64 {
        return Err(mlua::Error::external(format!(
            "{what}: use inteiro de tile"
        )));
    }
    Ok(value as i32)
}

fn budget(value: Option<f64>, s: &Shared) -> Result<u32> {
    let Some(v) = value else {
        return Ok(assets::DEFAULT_MAX_NODES);
    };
    if !v.is_finite() || v < 1.0 || v > assets::MAX_NODES_LIMIT as f64 {
        return Err(s.fail(api::EngineError::new(
            "E173",
            "max_nodes deve ficar entre 1 e 65536",
            "use max_nodes até 65536",
        )));
    }
    Ok(v as u32)
}

fn path_table(lua: &Lua, path: &[(i32, i32)]) -> Result<Table> {
    let out = lua.create_table()?;
    for (i, (x, y)) in path.iter().enumerate() {
        let cell = lua.create_table()?;
        cell.set("x", *x)?;
        cell.set("y", *y)?;
        out.set(i + 1, Value::Table(cell))?;
    }
    Ok(out)
}

fn nav_bad(msg: &str) -> api::EngineError {
    api::EngineError::new(
        "E173",
        format!("navigation request invalid: {msg}"),
        "use requests como lista de {sx,sy,tx,ty} inteiros",
    )
}
