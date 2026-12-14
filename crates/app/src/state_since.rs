//! Delta `state --since last` (ENGINE_VISION2 §4.14): baseline em
//! `out/state_last.json`, sem timestamps; só entidades novas/alteradas/removidas.

use std::collections::BTreeMap;
use std::path::Path;

use api::{EngineError, Formatter, Value};
use ecs::{EntityId, World};
use serde_json::{Value as Json, json};

use super::state_row;

const LAST_FILE: &str = "out/state_last.json";
pub(super) fn since_output(
    root: &Path,
    fmt: &dyn Formatter,
    world: &World,
    ids: &[EntityId],
    rows: &[Vec<Value>],
) -> Result<i32, EngineError> {
    let path = root.join(LAST_FILE);
    let previous = read_baseline(&path)?;
    let Some(previous) = previous else {
        let table = cli::tables::entities(rows.to_vec());
        save_baseline(root, world, ids)?;
        print!("{}", fmt.format("state", &table));
        return Ok(0);
    };
    let current: BTreeMap<String, Vec<Value>> = ids
        .iter()
        .zip(rows.iter())
        .map(|(id, _)| (id.raw().to_string(), base_row(world, *id)))
        .collect();
    let fields = vec![
        "change".into(),
        "id".into(),
        "name".into(),
        "tags".into(),
        "pos".into(),
        "vel".into(),
        "asset".into(),
    ];
    let mut changes: Vec<Vec<Value>> = Vec::new();
    for (id, row) in &current {
        match previous.get(id) {
            None => changes.push(prepend("new", row)),
            Some(old) if old != row => changes.push(prepend("changed", row)),
            _ => {}
        }
    }
    for (id, old) in &previous {
        if !current.contains_key(id) {
            let mut row = vec![Value::s("")]; // nome/pos etc vazios
            if old.len() > 1 {
                row[0] = old[1].clone(); // nome da linha antiga (base: id,name,...)
            }
            let id_value = id.parse::<i64>().unwrap_or(0);
            let mut full_row = vec![Value::i(id_value)];
            full_row.extend(row);
            full_row.resize(6, Value::s(""));
            changes.push(prepend("removed", &full_row));
        }
    }
    save_baseline(root, world, ids)?;
    let table = Value::table(fields, changes);
    print!("{}", fmt.format("changes", &table));
    Ok(0)
}

fn prepend(change: &str, row: &[Value]) -> Vec<Value> {
    let mut out = Vec::with_capacity(row.len() + 1);
    out.push(Value::s(change));
    out.extend(row.iter().cloned());
    out
}

fn base_row(world: &World, entity: EntityId) -> Vec<Value> {
    let row = state_row(world, entity, false);
    row.into_iter().take(6).collect()
}

fn read_baseline(path: &Path) -> Result<Option<BTreeMap<String, Vec<Value>>>, EngineError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(EngineError::new(
                "E142",
                format!("nÃ£o consegui ler baseline de state: {e}"),
                "apague out/state_last.json e rode engine state novamente",
            ));
        }
    };
    let raw: BTreeMap<String, Json> = serde_json::from_str(&text).map_err(|e| {
        EngineError::new(
            "E142",
            format!("baseline de state invÃ¡lida: {e}"),
            "apague out/state_last.json e rode engine state novamente",
        )
    })?;
    let mut out = BTreeMap::new();
    for (id, value) in raw {
        let Some(items) = value.as_array() else {
            continue;
        };
        let row: Vec<Value> = items
            .iter()
            .map(|item| {
                if let Some(s) = item.as_str() {
                    Value::s(s)
                } else if let Some(i) = item.as_i64() {
                    Value::i(i)
                } else if let Some(b) = item.as_bool() {
                    Value::Bool(b)
                } else {
                    Value::s("")
                }
            })
            .collect();
        out.insert(id, row);
    }
    Ok(Some(out))
}

pub(super) fn save_baseline(
    root: &Path,
    world: &World,
    ids: &[EntityId],
) -> Result<(), EngineError> {
    let mut map = serde_json::Map::new();
    for id in ids {
        let row = base_row(world, *id);
        let json: Vec<Json> = row.iter().map(value_to_json).collect();
        map.insert(id.raw().to_string(), Json::Array(json));
    }
    let path = root.join(LAST_FILE);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            EngineError::new(
                "E142",
                format!("nÃ£o consegui criar out/: {e}"),
                "verifique permissÃµes do projeto",
            )
        })?;
    }
    std::fs::write(&path, Json::Object(map).to_string()).map_err(|e| {
        EngineError::new(
            "E142",
            format!("nÃ£o consegui gravar baseline de state: {e}"),
            "verifique permissÃµes de out/",
        )
    })
}

fn value_to_json(value: &Value) -> Json {
    match value {
        Value::Str(s) => Json::String(s.clone()),
        Value::Int(i) => json!(i),
        Value::Bool(b) => Json::Bool(*b),
        _ => Json::String(String::new()),
    }
}
