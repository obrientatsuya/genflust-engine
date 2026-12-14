//! `engine state`: projeção somente-leitura do mundo (ENGINE_VISION2 §4.2),
//! com filtros `tag:`/`name:`/`id:` e delta `--since last` persistido em
//! `out/state_last.json` (sem timestamps; determinístico).

use std::path::Path;

use api::{EngineError, Formatter, Value};
use core::DEFAULT_SEED;
use ecs::{EntityId, World};

use crate::Project;

pub(crate) fn run(
    root: &Path,
    fmt: &dyn Formatter,
    filter: Option<&str>,
    full: bool,
    since: bool,
) -> Result<i32, EngineError> {
    let mut project = Project::build(root, DEFAULT_SEED)?;
    project.run_frames(0)?;
    let world = project.world.lock().expect("poisoned");
    let ids = select_entities(&world, filter)?;
    let rows: Vec<Vec<Value>> = ids
        .iter()
        .map(|entity| state_row(&world, *entity, full))
        .collect();
    if since {
        return since::since_output(root, fmt, &world, &ids, &rows);
    }
    let table = if full {
        cli::tables::entities_full(rows.clone())
    } else {
        cli::tables::entities(rows.clone())
    };
    since::save_baseline(root, &world, &ids)?;
    print!("{}", fmt.format("state", &table));
    Ok(0)
}

pub(crate) fn value(
    root: &Path,
    seed: u64,
    filter: Option<&str>,
    full: bool,
) -> Result<Value, EngineError> {
    let mut project = Project::build(root, seed)?;
    project.run_frames(0)?;
    let world = project.world.lock().expect("poisoned");
    let ids = select_entities(&world, filter)?;
    let rows = ids
        .iter()
        .map(|entity| state_row(&world, *entity, full))
        .collect();
    Ok(if full {
        cli::tables::entities_full(rows)
    } else {
        cli::tables::entities(rows)
    })
}

#[path = "state_since.rs"]
mod since;
fn select_entities(world: &World, filter: Option<&str>) -> Result<Vec<EntityId>, EngineError> {
    let Some(filter) = filter else {
        return Ok(world.active());
    };
    let Some((kind, value)) = filter.split_once(':') else {
        return Err(invalid_filter(filter));
    };
    match kind {
        "tag" => {
            let ids = world.by_tag(value);
            if ids.is_empty() {
                Err(no_match(world, filter))
            } else {
                Ok(ids)
            }
        }
        "name" => world
            .resolve(value)
            .map(|entity| vec![entity])
            .ok_or_else(|| no_match(world, filter)),
        "id" => {
            let raw: u64 = value.parse().map_err(|_| invalid_filter(filter))?;
            let entity = EntityId::from_raw(raw);
            match world.lifecycle(entity) {
                Ok(ecs::Lifecycle::Active) => Ok(vec![entity]),
                _ => Err(no_match(world, filter)),
            }
        }
        _ => Err(invalid_filter(filter)),
    }
}

fn invalid_filter(filter: &str) -> EngineError {
    EngineError::new(
        "E106",
        format!("filtro inválido: {filter}"),
        "use tag:nome, name:nome ou id:numero",
    )
}

fn no_match(world: &World, filter: &str) -> EngineError {
    let mut names = Vec::new();
    for entity in world.active() {
        if let Ok(Some(name)) = world.name(entity) {
            names.push(name.to_string());
        }
        if let Ok(tags) = world.tags(entity) {
            names.extend(tags.iter().cloned());
        }
    }
    names.sort();
    names.dedup();
    let query = filter.split_once(':').map(|(_, v)| v).unwrap_or(filter);
    let hint = crate::suggest::suggestion_owned(query, &names);
    EngineError::new(
        "E106",
        format!("filtro sem entidade ativa: {filter}"),
        if hint.is_empty() {
            "confira a tag/nome/ID ou rode engine state sem filtro".into()
        } else {
            format!("{hint}; ou rode engine state sem filtro")
        },
    )
}

fn state_row(world: &World, entity: EntityId, full: bool) -> Vec<Value> {
    let name = world.name(entity).ok().flatten().unwrap_or("").to_string();
    let tags = world
        .tags(entity)
        .map(|tags| tags.join(","))
        .unwrap_or_default();
    let pos = world
        .transform(entity)
        .map(|transform| format!("{:.1},{:.1}", transform.x.to_f64(), transform.y.to_f64()))
        .unwrap_or_else(|_| "-".to_string());
    let vel = world
        .velocity(entity)
        .map(|velocity| format!("{:.1},{:.1}", velocity.x.to_f64(), velocity.y.to_f64()))
        .unwrap_or_else(|_| "-".to_string());
    let asset = world
        .sprite(entity)
        .map(|sprite| sprite.asset.clone())
        .unwrap_or_default();

    let mut row = vec![Value::i(entity.raw() as i64)];
    if full {
        row.push(Value::i(entity.generation() as i64));
        row.push(Value::s(
            world
                .lifecycle(entity)
                .map(|lifecycle| format!("{lifecycle:?}"))
                .unwrap_or_default()
                .to_lowercase(),
        ));
    }
    row.extend([
        Value::s(name),
        Value::s(tags),
        Value::s(pos),
        Value::s(vel),
        Value::s(asset),
    ]);
    if full {
        let controller = world
            .controller(entity)
            .map(|c| c.module.clone())
            .unwrap_or_default();
        let props = world
            .props(entity)
            .map(|p| {
                p.0.iter()
                    .map(|(k, v)| format!("{k}={}", prop_text(v)))
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default();
        row.push(Value::s(controller));
        row.push(Value::s(props));
    }
    row
}

fn prop_text(value: &ecs::PropValue) -> String {
    match value {
        ecs::PropValue::Bool(v) => v.to_string(),
        ecs::PropValue::Int(v) => v.to_string(),
        ecs::PropValue::Float(v) => v.to_string(),
        ecs::PropValue::Str(v) => v.clone(),
    }
}
