//! `engine search "<intenção>"` (docs/visao.md §4.6): busca determinística
//! no schema Rust (funções/componentes) e nos exemplos executáveis.

use api::{Formatter, Value};
use schema::SchemaRegistry;

use crate::context_data;

pub fn search(fmt: &dyn Formatter, query: &str) -> Result<i32, api::EngineError> {
    let value = search_value(query);
    print!("{}", fmt.format("results", &value));
    Ok(0)
}

pub fn search_value(query: &str) -> Value {
    let registry = SchemaRegistry::builtin();
    let terms: Vec<String> = query
        .to_lowercase()
        .split_whitespace()
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect();
    let mut hits: Vec<(usize, String, String, String)> = Vec::new();
    for func in &registry.functions {
        let hay =
            format!("{} {} {}", func.qualified(), func.description, func.module).to_lowercase();
        let score = score(&hay, &terms);
        if score > 0 {
            hits.push((
                score,
                "function".into(),
                func.qualified(),
                format!("{} — {}", signature(func), func.description),
            ));
        }
    }
    for comp in &registry.components {
        let hay = format!("{} {}", comp.name, comp.description).to_lowercase();
        let score = score(&hay, &terms);
        if score > 0 {
            hits.push((
                score,
                "component".into(),
                comp.name.into(),
                comp.description.into(),
            ));
        }
    }
    for example in context_data::EXAMPLES {
        let hay = format!(
            "{} {} {} {}",
            example.topic, example.title, example.keywords, example.expect
        )
        .to_lowercase();
        let score = score(&hay, &terms);
        if score > 0 {
            hits.push((
                score + 1,
                "example".into(),
                example.topic.into(),
                example.title.into(),
            ));
        }
    }
    let lower = query.to_lowercase();
    if lower.contains("shake") || lower.contains("tremer") || lower.contains("camera") {
        hits.push((
            terms.len().max(1) + 2,
            "intent".into(),
            "gfx.cam".into(),
            "screen shake: desloque a câmera com gfx.cam(x, y) a cada tick".into(),
        ));
    }
    hits.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });
    hits.truncate(8);
    Value::table(
        vec!["kind".into(), "name".into(), "why".into()],
        hits.into_iter()
            .map(|(_, kind, name, why)| vec![Value::s(kind), Value::s(name), Value::s(why)])
            .collect(),
    )
}

fn score(hay: &str, terms: &[String]) -> usize {
    let mut score = 0;
    for term in terms {
        if hay.contains(term) {
            score += 1;
        } else if let Some(stem) = term.get(..5)
            && hay.contains(stem)
        {
            // Prefixo de 5 bytes só quando é fronteira de char (termo pode
            // ter multibyte vindo da query).
            score += 1;
        }
    }
    score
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

fn ty_name(ty: schema::FieldType) -> &'static str {
    match ty {
        schema::FieldType::Bool => "bool",
        schema::FieldType::Int => "int",
        schema::FieldType::Number => "num",
        schema::FieldType::String => "str",
        schema::FieldType::Fixed => "fixed",
        schema::FieldType::Entity => "entity",
        schema::FieldType::Table => "table",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_terms_with_multibyte_chars_do_not_panic() {
        // `ççç` tem 6 bytes; o antigo `&term[..5]` fatiaria no meio de um char.
        let _ = search_value("ççç");
        let _ = search_value("ççç screen");
        let _ = search_value("ação");
    }
}
