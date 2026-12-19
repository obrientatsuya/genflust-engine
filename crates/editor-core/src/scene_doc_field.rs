//! Field projection helpers shared by scene views: default/rendered field
//! views, schema field specs and Fixed-to-TOML conversion.
use schema::{Field, FieldType};

use super::scene_doc_types::{FieldOrigin, FieldSpecView, SceneFieldView};
use super::scene_doc_values::{parse_literal, render};
pub(crate) fn default_for(f: &Field) -> (toml::Value, FieldOrigin) {
    let v = f
        .default
        .and_then(parse_literal)
        .unwrap_or_else(|| toml::Value::String(String::new()));
    (v, FieldOrigin::SchemaDefault)
}

pub(crate) fn field_view(f: &Field, value: toml::Value, origin: FieldOrigin) -> SceneFieldView {
    let value_text = render(&value);
    let numeric = matches!(value, toml::Value::Integer(_) | toml::Value::Float(_))
        && matches!(f.ty, FieldType::Fixed | FieldType::Int | FieldType::Number);
    SceneFieldView {
        name: f.name.into(),
        value: value_text,
        numeric,
        kind: f.ty.toml().into(),
        description: f.description.into(),
        required: f.required,
        default: f.default.map(str::to_string),
        min: f.min,
        max: f.max,
        origin,
    }
}

pub(crate) fn field_spec(f: &Field) -> FieldSpecView {
    FieldSpecView {
        name: f.name.into(),
        kind: f.ty.toml().into(),
        required: f.required,
        description: f.description.into(),
        default: f.default.map(str::to_string),
        min: f.min,
        max: f.max,
    }
}

pub(crate) fn fixed_toml(value: core::Fixed) -> toml::Value {
    let n = value.to_f64();
    if n.fract() == 0.0 && n.abs() < 9.0e15 {
        toml::Value::Integer(n as i64)
    } else {
        toml::Value::Float(n)
    }
}
