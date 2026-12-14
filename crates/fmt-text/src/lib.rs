//! Formatter de texto humano (`--format text`): mesma árvore `Value` dos
//! encoders TOON/JSON, sem ramificação no core (ENGINE_VISION2 §4.12).

use api::{Formatter, Value};

pub struct Text;

impl Formatter for Text {
    fn name(&self) -> &'static str {
        "text"
    }

    fn format(&self, title: &str, value: &Value) -> String {
        let mut out = String::new();
        if !title.is_empty() {
            out.push_str(title);
            out.push_str(":\n");
        }
        match value {
            Value::Table { fields, rows } => {
                for row in rows {
                    let line = fields
                        .iter()
                        .zip(row)
                        .map(|(field, value)| format!("{field}={}", scalar(value)))
                        .collect::<Vec<_>>()
                        .join("  ");
                    out.push_str("  ");
                    out.push_str(&line);
                    out.push('\n');
                }
            }
            Value::Map(items) => {
                for (key, value) in items {
                    out.push_str("  ");
                    out.push_str(key);
                    out.push_str(": ");
                    out.push_str(&scalar(value));
                    out.push('\n');
                }
            }
            other => {
                out.push_str(&scalar(other));
                out.push('\n');
            }
        }
        out
    }
}

fn scalar(value: &Value) -> String {
    match value {
        Value::Str(s) => s.replace('\n', "\\n").replace('\r', "\\r"),
        Value::Int(i) => i.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Table { .. } | Value::Map(_) => "(estrutura)".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::Text;
    use api::{Formatter, Value};

    #[test]
    fn table_is_stable() {
        let value = Value::table(
            vec!["id".into(), "tag".into()],
            vec![
                vec![Value::i(1), Value::s("player")],
                vec![Value::i(2), Value::s("enemy")],
            ],
        );
        assert_eq!(
            Text.format("entities", &value),
            "entities:\n  id=1  tag=player\n  id=2  tag=enemy\n"
        );
    }

    #[test]
    fn map_and_special_strings() {
        let value = Value::map(vec![
            ("name".into(), Value::s("a\nb")),
            ("ok".into(), Value::Bool(true)),
        ]);
        assert_eq!(
            Text.format("state", &value),
            "state:\n  name: a\\nb\n  ok: true\n"
        );
    }
}
