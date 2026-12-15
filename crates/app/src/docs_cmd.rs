//! Contexto L1/L2 (ENGINE_VISION2 §4.6/§4.15): `engine docs <tópico>`,
//! `engine examples <tema>` e `engine search "<intenção>"` derivados do
//! schema Rust (R14) e do catálogo de exemplos executáveis. Saída estruturada
//! sempre pelo Formatter (R12) e limitada por `--budget`.

use std::path::Path;

use api::{EngineError, Formatter, Value};
use schema::{FieldType, SchemaRegistry};

use crate::context_data::{self, Example};

pub fn docs(root: &Path, fmt: &dyn Formatter, topic: &str) -> Result<i32, EngineError> {
    let value = docs_value_root(root, topic)?;
    print!("{}", fmt.format("docs", &value));
    Ok(0)
}

/// Docs com camada de plugins ativos (`plugins` / `plugin <nome>`).
pub fn docs_value_root(root: &Path, topic: &str) -> Result<Value, EngineError> {
    let topic = topic.trim();
    let normalized = topic
        .strip_prefix("plugin:")
        .or_else(|| topic.strip_prefix("plugin "));
    let plugin_name = if topic == "plugins" {
        Some(None)
    } else {
        normalized.map(Some)
    };
    if let Some(plugin_name) = plugin_name {
        let config = cli::EngineConfig::load(root)?;
        let installed = crate::plugins::scan_manifests(root)?;
        if let Some(name) = plugin_name {
            let name = name.trim();
            if !config.plugins.enabled.iter().any(|n| n == name) {
                return Err(EngineError::new(
                    "E141",
                    format!("plugin não ativo: {name}"),
                    "ative com engine plugin add <nome> ou veja engine docs plugins",
                ));
            }
            let (dir, manifest) = installed.get(name).ok_or_else(|| {
                EngineError::new(
                    "E141",
                    format!("plugin não instalado: {name}"),
                    "use engine plugin list",
                )
            })?;
            let l0 = manifest.l0.clone().unwrap_or_default();
            let text = if l0.is_empty() {
                String::new()
            } else {
                std::fs::read_to_string(dir.join(l0)).unwrap_or_default()
            };
            return Ok(Value::map(vec![
                ("plugin".into(), Value::s(name)),
                ("version".into(), Value::s(&manifest.version)),
                ("l0".into(), Value::s(text)),
            ]));
        }
        let rows: Vec<Vec<Value>> = config
            .plugins
            .enabled
            .iter()
            .map(|name| {
                let version = installed
                    .get(name)
                    .map(|(_, m)| m.version.clone())
                    .unwrap_or_default();
                vec![Value::s(name), Value::s(version)]
            })
            .collect();
        return Ok(Value::table(vec!["name".into(), "version".into()], rows));
    }
    docs_value(topic)
}

pub fn docs_value(topic: &str) -> Result<Value, EngineError> {
    let registry = SchemaRegistry::builtin();
    let topic = topic.trim();
    if topic.is_empty() {
        let table = Value::table(
            vec!["module".into(), "functions".into()],
            registry_modules(&registry)
                .iter()
                .map(|m| {
                    let count = registry.functions.iter().filter(|f| f.module == *m).count();
                    vec![Value::s(*m), Value::i(count as i64)]
                })
                .collect(),
        );
        return Ok(Value::map(vec![
            ("modules".into(), table),
            (
                "next".into(),
                Value::s(
                    "engine docs <módulo|função> | engine examples <tema> | engine search \"intenção\"",
                ),
            ),
        ]));
    }
    if let Some(func) = lookup_function(&registry, topic) {
        let params = Value::table(
            vec!["name".into(), "type".into(), "required".into()],
            func.params
                .iter()
                .map(|(name, ty, required)| {
                    vec![
                        Value::s(*name),
                        Value::s(ty_name(*ty)),
                        Value::Bool(*required),
                    ]
                })
                .collect(),
        );
        return Ok(Value::map(vec![
            ("name".into(), Value::s(func.qualified())),
            ("signature".into(), Value::s(signature(func))),
            ("returns".into(), Value::s(func.returns)),
            ("description".into(), Value::s(func.description)),
            ("since".into(), Value::s(func.since)),
            ("params".into(), params),
        ]));
    }
    if let Some(module) = registry_modules(&registry)
        .into_iter()
        .find(|m| *m == topic)
    {
        return Ok(Value::table(
            vec!["name".into(), "signature".into(), "description".into()],
            registry
                .functions
                .iter()
                .filter(|f| f.module == module)
                .map(|f| {
                    vec![
                        Value::s(f.qualified()),
                        Value::s(signature(f)),
                        Value::s(f.description),
                    ]
                })
                .collect(),
        ));
    }
    if let Some(comp) = registry.component(topic) {
        let fields = Value::table(
            vec![
                "name".into(),
                "type".into(),
                "required".into(),
                "description".into(),
            ],
            comp.fields
                .iter()
                .map(|f| {
                    vec![
                        Value::s(f.name),
                        Value::s(f.ty.toml()),
                        Value::Bool(f.required),
                        Value::s(f.description),
                    ]
                })
                .collect(),
        );
        return Ok(Value::map(vec![
            ("component".into(), Value::s(comp.name)),
            ("description".into(), Value::s(comp.description)),
            ("requires".into(), Value::s(comp.requires.join(","))),
            ("fields".into(), fields),
        ]));
    }
    let candidates: Vec<String> = registry_modules(&registry)
        .into_iter()
        .map(str::to_string)
        .chain(registry.functions.iter().map(|f| f.qualified()))
        .chain(registry.components.iter().map(|c| c.name.to_string()))
        .collect();
    let hint = crate::suggest::suggestion_owned(topic, &candidates);
    Err(EngineError::new(
        "E141",
        format!("tópico de docs desconhecido: {topic}"),
        if hint.is_empty() {
            "use engine docs (lista módulos) ou engine examples".into()
        } else {
            format!("{hint}; ou use engine docs sem tópico")
        },
    ))
}

pub fn examples(fmt: &dyn Formatter, topic: &str) -> Result<i32, EngineError> {
    let value = examples_value(topic)?;
    let title = if topic.trim().is_empty() {
        "examples"
    } else {
        "example"
    };
    print!("{}", fmt.format(title, &value));
    Ok(0)
}

pub fn examples_value(topic: &str) -> Result<Value, EngineError> {
    let topic = topic.trim();
    if topic.is_empty() {
        return Ok(Value::table(
            vec!["topic".into(), "title".into()],
            context_data::EXAMPLES
                .iter()
                .map(|e| vec![Value::s(e.topic), Value::s(e.title)])
                .collect(),
        ));
    }
    let Some(example) = context_data::find(topic) else {
        let hint = crate::suggest::suggestion(topic, &context_data::topics());
        return Err(EngineError::new(
            "E141",
            format!("exemplo desconhecido: {topic}"),
            if hint.is_empty() {
                "use engine examples (lista temas)".into()
            } else {
                format!("{hint}; ou use engine examples sem tema")
            },
        ));
    };
    Ok(example_value(example))
}

pub fn example_value(example: &Example) -> Value {
    let files = Value::table(
        vec!["path".into(), "code".into()],
        example
            .files
            .iter()
            .map(|(path, code)| vec![Value::s(*path), Value::s(*code)])
            .collect(),
    );
    Value::map(vec![
        ("topic".into(), Value::s(example.topic)),
        ("title".into(), Value::s(example.title)),
        ("expect".into(), Value::s(example.expect)),
        ("files".into(), files),
    ])
}

pub fn api_value() -> Value {
    schema::emit::api_value(&SchemaRegistry::builtin())
}

fn registry_modules(registry: &SchemaRegistry) -> Vec<&'static str> {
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

fn lookup_function<'a>(
    registry: &'a SchemaRegistry,
    topic: &str,
) -> Option<&'a schema::FunctionSchema> {
    if let Some((module, name)) = topic.split_once('.') {
        return registry.function(module, name);
    }
    registry.functions.iter().find(|f| f.name == topic)
}

fn signature(func: &schema::FunctionSchema) -> String {
    let params = func
        .params
        .iter()
        .map(|(name, ty, required)| {
            let opt = if *required { "" } else { "?" };
            format!("{name}{opt}:{}", ty_name(*ty))
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{}({}) -> {}", func.qualified(), params, func.returns)
}

fn ty_name(ty: FieldType) -> &'static str {
    match ty {
        FieldType::Bool => "bool",
        FieldType::Int => "int",
        FieldType::Number => "num",
        FieldType::String => "str",
        FieldType::Fixed => "fixed",
        FieldType::Entity => "entity",
        FieldType::Table => "table",
    }
}
