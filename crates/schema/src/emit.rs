//! Geração determinística de contratos derivados (R12/R14): `.d.luau`,
//! metadados de editor (TOML), docs resumidas e valor estruturado para
//! `engine api`. Mesmo registro → mesmos bytes em qualquer SO.

use api::Value;

use crate::registry::{FieldType, FunctionSchema, SCENE_SCHEMA, SNAPSHOT_SCHEMA, SchemaRegistry};

pub fn d_luau(registry: &SchemaRegistry) -> String {
    let mut out = String::from(
        "--!strict\n-- Gerado por genflust schema (fonte única R14); não edite à mão.\n",
    );
    out.push_str("export type EntityId = number\n");
    out.push_str("export type Payload = { [string]: boolean | number | string }\n\n");
    for module in modules(registry) {
        out.push_str(&format!("declare {}: {{\n", module));
        for func in registry.functions.iter().filter(|f| f.module == module) {
            out.push_str(&format!("    {}: {},\n", func.name, luau_signature(func)));
        }
        out.push_str("}\n");
    }
    for func in registry.functions.iter().filter(|f| f.module == "global") {
        out.push_str(&format!("declare function {}\n", luau_global(func)));
    }
    out
}

fn modules(registry: &SchemaRegistry) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = registry
        .functions
        .iter()
        .map(|f| f.module)
        .filter(|m| *m != "global")
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

fn params(func: &FunctionSchema) -> String {
    func.params
        .iter()
        .map(|(name, ty, required)| {
            let optional = if *required { "" } else { "?" };
            format!("{name}: {}{optional}", ty.luau())
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn luau_signature(func: &FunctionSchema) -> String {
    format!("({}) -> {}", params(func), func.returns)
}

fn luau_global(func: &FunctionSchema) -> String {
    format!("{}({}): {}", func.name, params(func), func.returns)
}

pub fn docs_markdown(registry: &SchemaRegistry) -> String {
    let mut out = String::from("# API Genflust (gerado do schema)\n\n");
    out.push_str(&format!(
        "scene_schema: {SCENE_SCHEMA} · snapshot_schema: {SNAPSHOT_SCHEMA}\n\n"
    ));
    out.push_str("## Funções\n\n");
    for module in modules(registry) {
        out.push_str(&format!("### {module}\n\n"));
        for func in registry.functions.iter().filter(|f| f.module == module) {
            out.push_str(&format!(
                "- `{}` — {}\n",
                func.qualified(),
                func.description
            ));
        }
    }
    out.push_str("\n## Componentes\n\n");
    for comp in &registry.components {
        let requires = if comp.requires.is_empty() {
            "—".to_string()
        } else {
            comp.requires.join(", ")
        };
        out.push_str(&format!(
            "- `{}` — {} (requer: {})\n",
            comp.name, comp.description, requires
        ));
        for field in comp.fields {
            out.push_str(&format!(
                "  - `{}`: {} ({}){}\n",
                field.name,
                field.ty.toml(),
                field.description,
                if field.required { "" } else { ", opcional" }
            ));
        }
    }
    out
}

pub fn editor_toml(registry: &SchemaRegistry) -> String {
    let mut out =
        String::from("# Gerado por genflust schema; metadados para editor/validação (R14).\n");
    out.push_str(&format!("scene_schema = {SCENE_SCHEMA}\n"));
    out.push_str(&format!("snapshot_schema = {SNAPSHOT_SCHEMA}\n\n"));
    for comp in &registry.components {
        out.push_str("[[component]]\n");
        out.push_str(&format!("name = \"{}\"\n", comp.name));
        out.push_str(&format!("description = \"{}\"\n", escape(comp.description)));
        out.push_str(&format!(
            "requires = [{}]\n",
            comp.requires
                .iter()
                .map(|r| format!("\"{r}\""))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        for field in comp.fields {
            out.push_str("[[component.field]]\n");
            out.push_str(&format!("name = \"{}\"\n", field.name));
            out.push_str(&format!("type = \"{}\"\n", field.ty.toml()));
            out.push_str(&format!("required = {}\n", field.required));
            out.push_str(&format!(
                "description = \"{}\"\n",
                escape(field.description)
            ));
            if let Some(default) = field.default {
                out.push_str(&format!("default = \"{}\"\n", escape(default)));
            }
            if let (Some(min), Some(max)) = (field.min, field.max) {
                out.push_str(&format!("min = {min}\nmax = {max}\n"));
            }
        }
        out.push('\n');
    }
    out
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn api_value(registry: &SchemaRegistry) -> Value {
    let functions = Value::table(
        vec![
            "module".into(),
            "name".into(),
            "params".into(),
            "returns".into(),
            "since".into(),
            "description".into(),
        ],
        registry
            .functions
            .iter()
            .map(|f| {
                vec![
                    Value::s(f.module),
                    Value::s(f.name),
                    Value::s(params_summary(f)),
                    Value::s(f.returns),
                    Value::s(f.since),
                    Value::s(f.description),
                ]
            })
            .collect(),
    );
    let components = Value::table(
        vec![
            "name".into(),
            "requires".into(),
            "fields".into(),
            "description".into(),
        ],
        registry
            .components
            .iter()
            .map(|c| {
                vec![
                    Value::s(c.name),
                    Value::s(if c.requires.is_empty() {
                        "—".to_string()
                    } else {
                        c.requires.join(",")
                    }),
                    Value::s(
                        c.fields
                            .iter()
                            .map(|f| format!("{}:{}", f.name, f.ty.toml()))
                            .collect::<Vec<_>>()
                            .join(","),
                    ),
                    Value::s(c.description),
                ]
            })
            .collect(),
    );
    Value::map(vec![
        (
            "api".into(),
            Value::s(crate::registry::ENGINE_API_VERSION.to_string()),
        ),
        ("scene_schema".into(), Value::i(SCENE_SCHEMA as i64)),
        ("snapshot_schema".into(), Value::i(SNAPSHOT_SCHEMA as i64)),
        ("functions".into(), functions),
        ("components".into(), components),
    ])
}

fn params_summary(func: &FunctionSchema) -> String {
    func.params
        .iter()
        .map(|(name, ty, required)| {
            let suffix = if *required { "" } else { "?" };
            format!("{name}{suffix}:{}", ty_name(*ty))
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn ty_name(ty: FieldType) -> &'static str {
    match ty {
        FieldType::Bool => "bool",
        FieldType::Int => "int",
        FieldType::Number => "num",
        FieldType::String => "str",
        FieldType::Fixed => "fixed",
        FieldType::Entity => "ent",
        FieldType::Table => "table",
    }
}
