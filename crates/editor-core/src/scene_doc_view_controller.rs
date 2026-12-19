//! Inspector fields for persistent props and the controller (module, interests,
//! initial state) with preset/schema origins.
use std::collections::BTreeSet;

use schema::SchemaRegistry;

use super::scene_doc_field::field_view;
use super::scene_doc_types::{FieldOrigin, SceneComponentView, SceneFieldView};
use super::scene_doc_values::{prop_toml, render};
pub(crate) fn props_view(
    raw_comp: Option<&toml::Value>,
    resolved: Option<&core::SceneEntity>,
) -> Option<SceneComponentView> {
    let raw_table = raw_comp.and_then(|v| v.as_table());
    let resolved_props = resolved.map(|e| &e.components.props);
    if raw_comp.is_none() && resolved_props.is_none_or(|p| p.is_empty()) {
        return None;
    }
    let mut keys = BTreeSet::new();
    if let Some(table) = raw_table {
        for k in table.keys() {
            keys.insert(k.clone());
        }
    }
    if let Some(props) = resolved_props {
        for k in props.keys() {
            keys.insert(k.clone());
        }
    }
    let mut fields = Vec::new();
    for name in keys {
        let raw_v = raw_table.and_then(|t| t.get(&name));
        let (value_v, origin) = if let Some(v) = raw_v {
            (v.clone(), FieldOrigin::Explicit)
        } else if let Some(p) = resolved_props.and_then(|p| p.get(&name)) {
            (prop_toml(p), FieldOrigin::Preset)
        } else {
            continue;
        };
        let numeric = matches!(value_v, toml::Value::Integer(_) | toml::Value::Float(_));
        fields.push(SceneFieldView {
            name,
            value: render(&value_v),
            numeric,
            kind: if numeric { "number" } else { "scalar" }.into(),
            description: "persistent controller state".into(),
            required: false,
            default: None,
            min: None,
            max: None,
            origin,
        });
    }
    Some(SceneComponentView {
        name: "props".into(),
        description: "persistent scalar controller state".into(),
        requires: Vec::new(),
        fields,
    })
}

pub(crate) fn controller_view(
    raw: &toml::Value,
    resolved: Option<&core::SceneEntity>,
) -> Option<SceneComponentView> {
    let raw_ctrl = raw.get("controller").and_then(|v| v.as_table());
    let resolved_ctrl = resolved.and_then(|e| e.controller.as_ref());
    if raw_ctrl.is_none() && resolved_ctrl.is_none() {
        return None;
    }
    let schema = SchemaRegistry::builtin().component("controller").cloned();
    let mut fields = Vec::new();
    let presetted = raw_ctrl.is_none();
    let module = raw_ctrl
        .and_then(|t| t.get("module"))
        .and_then(|v| v.as_str())
        .or_else(|| resolved_ctrl.map(|c| c.module.as_str()))
        .unwrap_or("")
        .to_string();
    if let Some(f) = schema
        .as_ref()
        .and_then(|s| s.fields.iter().find(|f| f.name == "module"))
    {
        fields.push(field_view(
            f,
            toml::Value::String(module.clone()),
            if raw_ctrl.and_then(|t| t.get("module")).is_some() {
                FieldOrigin::Explicit
            } else if presetted && resolved_ctrl.is_some() {
                FieldOrigin::Preset
            } else {
                FieldOrigin::SchemaDefault
            },
        ));
    }
    let events = raw_ctrl
        .and_then(|t| t.get("events"))
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .or_else(|| resolved_ctrl.map(|c| c.events.clone()))
        .unwrap_or_default();
    if let Some(f) = schema
        .as_ref()
        .and_then(|s| s.fields.iter().find(|f| f.name == "events"))
    {
        fields.push(SceneFieldView {
            name: "events".into(),
            value: events.join(","),
            numeric: false,
            kind: "list".into(),
            description: f.description.into(),
            required: false,
            default: Some("[]".into()),
            min: None,
            max: None,
            origin: if raw_ctrl.and_then(|t| t.get("events")).is_some() {
                FieldOrigin::Explicit
            } else if presetted && !events.is_empty() {
                FieldOrigin::Preset
            } else {
                FieldOrigin::SchemaDefault
            },
        });
    }
    let raw_state = raw_ctrl
        .and_then(|t| t.get("state"))
        .and_then(|v| v.as_table());
    let mut state_keys = BTreeSet::new();
    if let Some(t) = raw_state {
        state_keys.extend(t.keys().cloned());
    }
    if let Some(c) = resolved_ctrl {
        state_keys.extend(c.state.keys().cloned());
    }
    for key in state_keys {
        let raw_v = raw_state.and_then(|t| t.get(&key));
        let (value_v, origin) = if let Some(v) = raw_v {
            (v.clone(), FieldOrigin::Explicit)
        } else if let Some(v) = resolved_ctrl.and_then(|c| c.state.get(&key)) {
            (prop_toml(v), FieldOrigin::Preset)
        } else {
            continue;
        };
        let numeric = matches!(value_v, toml::Value::Integer(_) | toml::Value::Float(_));
        fields.push(SceneFieldView {
            name: key,
            value: render(&value_v),
            numeric,
            kind: if numeric { "number" } else { "scalar" }.into(),
            description: "initial controller state".into(),
            required: false,
            default: None,
            min: None,
            max: None,
            origin,
        });
    }
    Some(SceneComponentView {
        name: "controller".into(),
        description: schema
            .map(|s| s.description.to_string())
            .unwrap_or_default(),
        requires: Vec::new(),
        fields,
    })
}
