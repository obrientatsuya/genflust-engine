//! Raw TOML mutation helpers and schema/preset fallbacks shared by the scene
//! editor modules (component defaults, dependency lookup, typed parsing).

use api::EngineError;
use schema::{FieldType, SchemaRegistry};

use super::scene_doc_types::{FieldOrigin, SceneEntityView, scene_err};
use super::scene_doc_values::parse_literal;
pub(crate) fn entity_mut<'a>(
    doc: &'a mut toml::Value,
    key: &str,
) -> Result<&'a mut toml::Value, EngineError> {
    doc.get_mut("entities")
        .and_then(|v| v.as_array_mut())
        .and_then(|list| {
            list.iter_mut()
                .find(|e| e.get("key").and_then(|k| k.as_str()) == Some(key))
        })
        .ok_or_else(|| scene_err(format!("entity not found: {key}"), "pick a scene entity"))
}

pub(crate) fn ensure_entities(doc: &mut toml::Value) -> Result<&mut Vec<toml::Value>, EngineError> {
    let table = doc
        .as_table_mut()
        .ok_or_else(|| scene_err("scene root is not a table", "use schema = 1"))?;
    let entry = table
        .entry("entities".to_string())
        .or_insert_with(|| toml::Value::Array(Vec::new()));
    entry
        .as_array_mut()
        .ok_or_else(|| scene_err("entities is not an array", "use [[entities]]"))
}

pub(crate) fn components_mut(
    entity: &mut toml::Value,
) -> Result<&mut toml::map::Map<String, toml::Value>, EngineError> {
    let table = entity
        .as_table_mut()
        .ok_or_else(|| scene_err("entity is not a table", "fix scene TOML"))?;
    let comps = table
        .entry("components".to_string())
        .or_insert_with(|| toml::Value::Table(toml::map::Map::new()));
    comps
        .as_table_mut()
        .ok_or_else(|| scene_err("components is not a table", "fix scene TOML"))
}

pub(crate) fn materialize_controller<'a>(
    entity: &'a mut toml::Value,
    view: &SceneEntityView,
) -> Result<&'a mut toml::map::Map<String, toml::Value>, EngineError> {
    let table = entity
        .as_table_mut()
        .ok_or_else(|| scene_err("entity is not a table", "fix scene TOML"))?;
    if !table.contains_key("controller") {
        let ctrl_view = view
            .components
            .iter()
            .find(|c| c.name == "controller")
            .ok_or_else(|| {
                scene_err(
                    format!("{} has no controller", view.key),
                    "add controller first",
                )
            })?;
        let mut ctrl = toml::map::Map::new();
        for f in &ctrl_view.fields {
            if f.name == "module" {
                ctrl.insert("module".into(), toml::Value::String(f.value.clone()));
            } else if f.name == "events" {
                if f.origin == FieldOrigin::Preset && f.value.trim().is_empty() {
                    continue;
                }
                ctrl.insert("events".into(), parse_string_list(&f.value)?);
            } else {
                let state = ctrl
                    .entry("state".to_string())
                    .or_insert_with(|| toml::Value::Table(toml::map::Map::new()))
                    .as_table_mut()
                    .ok_or_else(|| scene_err("controller state invalid", "fix TOML"))?;
                state.insert(
                    f.name.clone(),
                    parse_literal(&f.value).unwrap_or(toml::Value::String(f.value.clone())),
                );
            }
        }
        table.insert("controller".into(), toml::Value::Table(ctrl));
    }
    table
        .get_mut("controller")
        .and_then(|v| v.as_table_mut())
        .ok_or_else(|| scene_err("controller is not a table", "fix scene TOML"))
}

pub(crate) fn ensure_component_table<'a>(
    entity: &'a mut toml::Value,
    view: &SceneEntityView,
    comp: &str,
) -> Result<&'a mut toml::map::Map<String, toml::Value>, EngineError> {
    let entity_table = entity
        .as_table_mut()
        .ok_or_else(|| scene_err("entity is not a table", "fix scene TOML"))?;
    let comps = entity_table
        .entry("components".to_string())
        .or_insert_with(|| toml::Value::Table(toml::map::Map::new()))
        .as_table_mut()
        .ok_or_else(|| scene_err("components is not a table", "fix scene TOML"))?;
    if !comps.contains_key(comp) {
        let comp_view = view
            .components
            .iter()
            .find(|c| c.name == comp)
            .ok_or_else(|| {
                scene_err(
                    format!("{} has no {comp} component", view.key),
                    "add the component first",
                )
            })?;
        let mut table = toml::map::Map::new();
        for f in &comp_view.fields {
            if f.origin == FieldOrigin::Explicit {
                continue;
            }
            // Inherited preset fields are materialized only when the loader
            // needs them (required) or they differ from schema defaults; this
            // avoids redundant overrides such as solid=false / flipx=false.
            let optional_default = f
                .default
                .as_deref()
                .is_some_and(|d| values_equal(&f.value, d));
            let materialize = (f.origin == FieldOrigin::Preset
                && (f.required || !optional_default))
                || (f.origin == FieldOrigin::SchemaDefault && f.required && f.default.is_some());
            if materialize {
                table.insert(
                    f.name.clone(),
                    parse_literal(&f.value).unwrap_or(toml::Value::String(f.value.clone())),
                );
            }
        }
        comps.insert(comp.to_string(), toml::Value::Table(table));
    }
    comps
        .get_mut(comp)
        .and_then(|v| v.as_table_mut())
        .ok_or_else(|| scene_err("component is not a table", "fix scene TOML"))
}

pub(crate) fn default_component_table(
    comp: &str,
    key: &str,
) -> Result<toml::map::Map<String, toml::Value>, EngineError> {
    let schema = SchemaRegistry::builtin()
        .component(comp)
        .cloned()
        .ok_or_else(|| {
            scene_err(
                format!("component not in schema: {comp}"),
                "use a schema component",
            )
        })?;
    let mut table = toml::map::Map::new();
    for field in schema.fields {
        match (comp, field.name) {
            ("transform", "x") | ("transform", "y") => {
                table.insert(field.name.into(), toml::Value::Integer(0));
            }
            ("sprite", "asset") => {
                table.insert("asset".into(), toml::Value::String(key.to_string()));
            }
            ("velocity", "vx") | ("velocity", "vy") => {
                table.insert(field.name.into(), toml::Value::Float(0.0));
            }
            ("collider", "w") | ("collider", "h") => {
                table.insert(field.name.into(), toml::Value::Integer(8));
            }
            _ => {
                if field.required && field.default.is_none() && field.ty != FieldType::Table {
                    table.insert(field.name.into(), toml::Value::String(String::new()));
                }
            }
        }
    }
    Ok(table)
}

pub(crate) fn dependents_of(view: &SceneEntityView, comp: &str) -> Vec<String> {
    let registry = SchemaRegistry::builtin();
    let mut out = Vec::new();
    for c in &view.components {
        let Some(schema) = registry.component(&c.name) else {
            continue;
        };
        if schema.requires.contains(&comp) {
            out.push(c.name.clone());
        }
    }
    out
}

pub(crate) fn parse_string_list(raw: &str) -> Result<toml::Value, EngineError> {
    let raw = raw.trim();
    let inner = raw
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(raw);
    let items: Vec<toml::Value> = inner
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            let name = s.trim_matches('"').trim_matches('\'').to_string();
            if name.is_empty() {
                Err(scene_err("empty event name", "use comma-separated names"))
            } else {
                Ok(toml::Value::String(name))
            }
        })
        .collect::<Result<_, _>>()?;
    Ok(toml::Value::Array(items))
}

pub(crate) fn parse_value(
    old: &Option<toml::Value>,
    raw: &str,
) -> Result<toml::Value, EngineError> {
    let raw = raw.trim();
    let invalid = || {
        scene_err(
            format!("invalid value: {raw}"),
            "use a number, true/false or text",
        )
    };
    match old {
        Some(toml::Value::Integer(_)) => raw
            .parse::<i64>()
            .map(toml::Value::Integer)
            .map_err(|_| invalid()),
        Some(toml::Value::Float(_)) => {
            let v = raw.parse::<f64>().map_err(|_| invalid())?;
            if !v.is_finite() {
                return Err(invalid());
            }
            Ok(toml::Value::Float(v))
        }
        Some(toml::Value::Boolean(_)) => raw
            .parse::<bool>()
            .map(toml::Value::Boolean)
            .map_err(|_| invalid()),
        Some(toml::Value::String(_)) => Ok(toml::Value::String(raw.to_string())),
        Some(toml::Value::Array(_)) => parse_string_list(raw),
        _ => Ok(parse_literal(raw).unwrap_or_else(|| toml::Value::String(raw.to_string()))),
    }
}

pub(crate) fn number_literal(n: f64) -> toml::Value {
    if n.fract() == 0.0 && n.abs() < 9.0e15 {
        toml::Value::Integer(n as i64)
    } else {
        toml::Value::Float(n)
    }
}
pub(crate) fn values_equal(value: &str, default: &str) -> bool {
    let a = parse_literal(value);
    let b = parse_literal(default);
    match (a, b) {
        (Some(toml::Value::Boolean(x)), Some(toml::Value::Boolean(y))) => x == y,
        (Some(toml::Value::Integer(x)), Some(toml::Value::Integer(y))) => x == y,
        (Some(toml::Value::Integer(x)), Some(toml::Value::Float(y)))
        | (Some(toml::Value::Float(y)), Some(toml::Value::Integer(x))) => x as f64 == y,
        (Some(toml::Value::Float(x)), Some(toml::Value::Float(y))) => x == y,
        (Some(toml::Value::String(x)), Some(toml::Value::String(y))) => x == y,
        _ => value.trim() == default.trim(),
    }
}

pub(crate) fn preset_controller(preset: Option<&str>) -> Option<(String, Vec<String>)> {
    let p = core::presets::preset(preset?)?;
    let module = p.controller?.to_string();
    let events = p.events.iter().map(|s| s.to_string()).collect();
    Some((module, events))
}

pub(crate) fn preset_component_value(
    preset: Option<&str>,
    comp: &str,
    field: &str,
) -> Option<toml::Value> {
    let p = core::presets::preset(preset?)?;
    match (comp, field) {
        ("sprite", "asset") => p.sprite.map(|s| toml::Value::String(s.to_string())),
        ("collider", "w") => p.collider.map(|(w, _, _)| number_literal(w.to_f64())),
        ("collider", "h") => p.collider.map(|(_, h, _)| number_literal(h.to_f64())),
        ("collider", "solid") => p.collider.map(|(_, _, solid)| toml::Value::Boolean(solid)),
        ("transform", "x") => p.transform.map(|(x, _)| number_literal(x.to_f64())),
        ("transform", "y") => p.transform.map(|(_, y)| number_literal(y.to_f64())),
        _ => None,
    }
}
