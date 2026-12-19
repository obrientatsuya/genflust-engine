//! Detailed component/controller/props field projections with preset/schema
//! origins and schema field metadata (limits/defaults/descriptions).
use std::collections::BTreeMap;

use schema::SchemaRegistry;

use super::scene_doc_types::{
    FieldOrigin, SceneComponentView, SceneEntityView, SceneFieldView, SceneMessageView,
};
use super::scene_doc_values::render;
const COMPONENT_ORDER: &[&str] = &[
    "transform",
    "sprite",
    "velocity",
    "collider",
    "props",
    "controller",
];

use super::scene_doc_view_controller::{controller_view, props_view};

pub(crate) fn entity_view(raw: &toml::Value, resolved: Option<&core::Scene>) -> SceneEntityView {
    let key = raw
        .get("key")
        .and_then(|v| v.as_str())
        .unwrap_or("?")
        .to_string();
    let resolved_entity = resolved.and_then(|s| s.entities.iter().find(|e| e.key == key));
    let preset = raw
        .get("preset")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let tags = resolved_entity
        .map(|e| e.tags.clone())
        .or_else(|| {
            raw.get("tags").and_then(|v| v.as_array()).map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
        })
        .unwrap_or_default();
    let raw_comps = raw.get("components").and_then(|v| v.as_table());
    let registry = SchemaRegistry::builtin();
    let mut components = Vec::new();
    for name in COMPONENT_ORDER {
        if *name == "controller" {
            if let Some(view) = controller_view(raw, resolved_entity) {
                components.push(view);
            }
            continue;
        }
        let raw_comp = raw_comps.and_then(|t| t.get(*name));
        if *name == "props" {
            if let Some(view) = props_view(raw_comp, resolved_entity) {
                components.push(view);
            }
            continue;
        }
        let resolved_present = resolved_entity.is_some_and(|e| match *name {
            "transform" => e.components.transform.is_some(),
            "sprite" => e.components.sprite.is_some(),
            "velocity" => e.components.velocity.is_some(),
            "collider" => e.components.collider.is_some(),
            _ => false,
        });
        if raw_comp.is_none() && !resolved_present {
            continue;
        }
        let schema = registry.component(name);
        let resolved_values = resolved_component_values(name, resolved_entity);
        components.push(component_view(
            name,
            schema,
            raw_comp,
            &resolved_values,
            resolved_present,
        ));
    }
    // Preserve unknown explicit components for diagnostics visibility.
    if let Some(table) = raw_comps {
        for (name, value) in table {
            if COMPONENT_ORDER.contains(&name.as_str()) {
                continue;
            }
            components.push(component_view(
                name,
                None,
                Some(value),
                &BTreeMap::new(),
                false,
            ));
        }
    }
    let raw_table = raw.as_table();
    let parent = raw
        .get("parent")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let socket = raw
        .get("socket")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let attach_align = raw
        .get("attach_align")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let remove_policy = raw
        .get("remove_policy")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let references = raw
        .get("references")
        .and_then(|v| v.as_table())
        .map(|t| {
            t.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default();
    let messages = raw
        .get("messages")
        .and_then(|v| v.as_array())
        .map(|list| {
            list.iter()
                .map(|m| SceneMessageView {
                    name: m.get("name").and_then(|v| v.as_str()).unwrap_or("").into(),
                    target: m
                        .get("target")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .into(),
                    payload: m
                        .get("payload")
                        .and_then(|v| v.as_table())
                        .map(|t| t.iter().map(|(k, v)| (k.clone(), render(v))).collect())
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    let sockets = raw
        .get("sockets")
        .and_then(|v| v.as_table())
        .map(|t| t.keys().cloned().collect())
        .unwrap_or_default();
    let has_sprite = resolved_entity.is_some_and(|e| e.components.sprite.is_some())
        || raw_comps.is_some_and(|t| t.contains_key("sprite"));
    let _ = raw_table;
    SceneEntityView {
        key,
        preset,
        tags,
        components,
        parent,
        socket,
        attach_align,
        remove_policy,
        references,
        messages,
        sockets,
        has_sprite,
    }
}

fn component_view(
    name: &str,
    schema: Option<&schema::ComponentSchema>,
    raw_comp: Option<&toml::Value>,
    resolved_values: &BTreeMap<String, toml::Value>,
    resolved_present: bool,
) -> SceneComponentView {
    let raw_fields = raw_comp.and_then(|v| v.as_table());
    let mut fields = Vec::new();
    if let Some(schema) = schema {
        for f in schema.fields {
            let raw_v = raw_fields.and_then(|t| t.get(f.name));
            let (value_v, origin) = if let Some(v) = raw_v {
                (v.clone(), FieldOrigin::Explicit)
            } else if raw_comp.is_none() && resolved_present {
                match resolved_values.get(f.name) {
                    Some(v) => (v.clone(), FieldOrigin::Preset),
                    None => default_for(f),
                }
            } else {
                default_for(f)
            };
            fields.push(field_view(f, value_v, origin));
        }
        if schema.fields.is_empty() && raw_fields.is_some() {}
    } else if let Some(table) = raw_fields {
        for (key, v) in table {
            if v.is_table() || v.is_array() {
                continue;
            }
            fields.push(SceneFieldView {
                name: key.clone(),
                value: render(v),
                numeric: v.is_integer() || v.is_float(),
                kind: "unknown".into(),
                description: String::new(),
                required: false,
                default: None,
                min: None,
                max: None,
                origin: FieldOrigin::Explicit,
            });
        }
    }
    // Unknown explicit fields in known components are still visible for diagnostics.
    if let (Some(schema), Some(table)) = (schema, raw_fields) {
        for (key, v) in table {
            if !schema.fields.iter().any(|f| f.name == key) && !v.is_table() && !v.is_array() {
                fields.push(SceneFieldView {
                    name: key.clone(),
                    value: render(v),
                    numeric: v.is_integer() || v.is_float(),
                    kind: "unknown".into(),
                    description: String::new(),
                    required: false,
                    default: None,
                    min: None,
                    max: None,
                    origin: FieldOrigin::Explicit,
                });
            }
        }
    }
    SceneComponentView {
        name: name.into(),
        description: schema
            .map(|s| s.description.to_string())
            .unwrap_or_default(),
        requires: schema
            .map(|s| s.requires.iter().map(|r| r.to_string()).collect())
            .unwrap_or_default(),
        fields,
    }
}

pub(crate) use super::scene_doc_field::field_spec;
use super::scene_doc_field::{default_for, field_view, fixed_toml};

fn resolved_component_values(
    name: &str,
    entity: Option<&core::SceneEntity>,
) -> BTreeMap<String, toml::Value> {
    let mut out = BTreeMap::new();
    let Some(entity) = entity else {
        return out;
    };
    match name {
        "transform" => {
            if let Some(t) = &entity.components.transform {
                out.insert("x".into(), fixed_toml(t.x));
                out.insert("y".into(), fixed_toml(t.y));
            }
        }
        "sprite" => {
            if let Some(s) = &entity.components.sprite {
                out.insert("asset".into(), toml::Value::String(s.asset.clone()));
            }
        }
        "velocity" => {
            if let Some(v) = &entity.components.velocity {
                out.insert("vx".into(), fixed_toml(v.vx));
                out.insert("vy".into(), fixed_toml(v.vy));
            }
        }
        "collider" => {
            if let Some(c) = &entity.components.collider {
                out.insert("w".into(), fixed_toml(c.w));
                out.insert("h".into(), fixed_toml(c.h));
                out.insert("solid".into(), toml::Value::Boolean(c.solid));
            }
        }
        _ => {}
    }
    out
}

pub(crate) fn transform_xy(entity: &SceneEntityView) -> (f64, f64) {
    let comp = entity.components.iter().find(|c| c.name == "transform");
    let get = |name: &str| {
        comp.and_then(|c| c.fields.iter().find(|f| f.name == name))
            .and_then(|f| f.value.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    (get("x"), get("y"))
}

pub(crate) fn controller_module(entity: &SceneEntityView) -> Option<&str> {
    entity
        .components
        .iter()
        .find(|c| c.name == "controller")
        .and_then(|c| c.fields.iter().find(|f| f.name == "module"))
        .map(|f| f.value.as_str())
}
