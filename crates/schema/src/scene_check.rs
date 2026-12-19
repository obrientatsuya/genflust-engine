//! Shared schema validation for scene component tables. `engine check` and the
//! scene editor inspector call these exact functions so invalid data gets the
//! same code/message/fix in both places (R14).
use api::EngineError;

use crate::{Field, FieldType, SchemaRegistry};

/// Components allowed under `[entities.components.*]` (controller lives at
/// `[entities.controller]`; props is an open scalar map).
pub const SCENE_COMPONENTS: &[&str] = &[
    "transform",
    "sprite",
    "velocity",
    "collider",
    "audio_source",
    "props",
];

pub fn schema_errors(rel: &str, doc: &toml::Value) -> Vec<EngineError> {
    let registry = SchemaRegistry::builtin();
    let known: Vec<&str> = registry.components.iter().map(|c| c.name).collect();
    let mut errors = Vec::new();
    let Some(entities) = doc.get("entities").and_then(|v| v.as_array()) else {
        return errors;
    };
    for entity in entities {
        let Some(components) = entity.get("components").and_then(|v| v.as_table()) else {
            continue;
        };
        let key = entity
            .get("key")
            .and_then(|v| v.as_str())
            .unwrap_or("<sem key>");
        for (name, value) in components {
            if !SCENE_COMPONENTS.contains(&name.as_str()) {
                errors.push(unknown_component(rel, key, name, &known));
                continue;
            }
            if name == "props" {
                if let Some(table) = value.as_table() {
                    for (prop, v) in table {
                        if !matches!(
                            v,
                            toml::Value::Boolean(_)
                                | toml::Value::Integer(_)
                                | toml::Value::Float(_)
                                | toml::Value::String(_)
                        ) {
                            errors.push(field_error(
                                rel,
                                key,
                                name,
                                prop,
                                format!(
                                    "valor não escalar em props.{prop}; use bool, número ou texto"
                                ),
                                "use um valor escalar serializável",
                            ));
                        }
                    }
                } else {
                    errors.push(field_error(
                        rel,
                        key,
                        name,
                        "map",
                        "props precisa ser uma tabela",
                        "use [entities.components.props] com chaves escalares",
                    ));
                }
                continue;
            }
            let Some(comp_schema) = registry.component(name) else {
                continue;
            };
            let Some(table) = value.as_table() else {
                errors.push(field_error(
                    rel,
                    key,
                    name,
                    name,
                    format!("componente {name} precisa ser uma tabela"),
                    &format!("use [entities.components.{name}]"),
                ));
                continue;
            };
            for field in comp_schema.fields {
                match table.get(field.name) {
                    None if field.required => errors.push(field_error(
                        rel,
                        key,
                        name,
                        field.name,
                        format!("campo obrigatório ausente em {name}: {}", field.name),
                        &format!("declare {} em [entities.components.{name}]", field.name),
                    )),
                    None => {}
                    Some(v) => {
                        if let Some((msg, fix)) = validate_value(field, v) {
                            errors.push(field_error(rel, key, name, field.name, msg, &fix));
                        }
                    }
                }
            }
            for field_name in table.keys() {
                if !comp_schema.fields.iter().any(|f| f.name == field_name) {
                    let allowed = comp_schema
                        .fields
                        .iter()
                        .map(|f| f.name)
                        .collect::<Vec<_>>()
                        .join(", ");
                    errors.push(field_error(
                        rel,
                        key,
                        name,
                        field_name,
                        format!("campo desconhecido em {name}: {field_name}"),
                        &format!("use um campo do schema: {allowed}"),
                    ));
                }
            }
        }
    }
    errors
}

/// Validate one field value against the schema field type/range. Returns the
/// same `(msg, fix)` pair consumed by `schema_errors` for check parity.
pub fn validate_value(field: &Field, value: &toml::Value) -> Option<(String, String)> {
    let name = field.name;
    let ty_ok = match field.ty {
        FieldType::Bool => value.is_bool(),
        FieldType::Int => value.is_integer(),
        FieldType::Number | FieldType::Fixed => value.is_integer() || value.is_float(),
        FieldType::String | FieldType::Entity => matches!(value, toml::Value::String(_)),
        FieldType::Table => value.is_table() || value.is_array(),
    };
    if !ty_ok {
        return Some((
            format!("campo {name} inválido: esperado {}", field.ty.toml()),
            format!("use {} no campo {name}", field.ty.toml()),
        ));
    }
    if field.min.is_some() || field.max.is_some() {
        let num = value
            .as_float()
            .or_else(|| value.as_integer().map(|i| i as f64));
        if let Some(n) = num {
            if let Some(min) = field.min
                && n < min
            {
                return Some((
                    format!("campo {name} fora do limite: {n} < {min}"),
                    format!("use {name} entre {min} e {}", field.max.unwrap_or(f64::MAX)),
                ));
            }
            if let Some(max) = field.max
                && n > max
            {
                return Some((
                    format!("campo {name} fora do limite: {n} > {max}"),
                    format!("use {name} entre {} e {max}", field.min.unwrap_or(f64::MIN)),
                ));
            }
        }
    }
    None
}

/// Error for one field with the exact wording `engine check` emits.
pub fn field_error(
    rel: &str,
    key: &str,
    comp: &str,
    field: &str,
    msg: impl Into<String>,
    fix: &str,
) -> EngineError {
    EngineError::new(
        "E039",
        format!("cena {rel}: entidade {key}: {comp}.{field}: {}", msg.into()),
        fix.to_string(),
    )
    .at(rel, 0)
}

fn unknown_component(rel: &str, key: &str, name: &str, known: &[&str]) -> EngineError {
    let supported = SCENE_COMPONENTS.join(", ");
    if known.contains(&name) {
        return EngineError::new(
            "E031",
            format!(
                "cena {rel}: entidade {key}: componente '{name}' não é declarado em entidades de cena"
            ),
            format!("use [entities.components.*] com: {supported}"),
        )
        .at(rel, 0);
    }
    EngineError::new(
        "E031",
        format!("cena {rel}: entidade {key}: componente desconhecido: {name}"),
        format!("use um componente do schema: {supported}"),
    )
    .at(rel, 0)
}
