//! Orçamento de contexto (ENGINE_VISION2 §4.14): todo comando estruturado
//! respeita `--budget N` (padrão 500; `--full` desliga), `--page N` pagina e o
//! truncamento é sempre encodado pelo Formatter (R12) com contagem e dica.

use api::{Formatter, Value};

pub const DEFAULT_BUDGET: usize = 500;

/// Estimativa determinística sem tokenizer: bytes / 4 (arredonda para cima).
pub fn token_estimate(text: &str) -> usize {
    text.len().div_ceil(4)
}

pub struct BudgetFormatter {
    inner: Box<dyn Formatter>,
    budget: usize,
    full: bool,
    page: usize,
}

impl BudgetFormatter {
    pub fn new(inner: Box<dyn Formatter>, budget: usize, full: bool, page: usize) -> Self {
        Self {
            inner,
            budget: budget.max(1),
            full,
            page: page.max(1),
        }
    }

    fn formatted(&self, title: &str, value: &Value) -> String {
        self.inner.format(title, value)
    }

    fn fits(&self, text: &str) -> bool {
        token_estimate(text) <= self.budget
    }

    fn footer(&self, remaining: usize, page: usize) -> String {
        let next = page + 1;
        let hint = format!("+{remaining} itens (--full ou --page {next})");
        let map = Value::map(vec![
            ("truncated".into(), Value::Bool(true)),
            ("remaining".into(), Value::i(remaining as i64)),
            ("cursor".into(), Value::i(next as i64)),
            ("hint".into(), Value::s(hint)),
        ]);
        self.inner.format("", &map)
    }

    fn trim_table(
        &self,
        title: &str,
        fields: &[String],
        rows: &[Vec<Value>],
        offset: usize,
    ) -> (String, usize) {
        let total = rows.len();
        let available: Vec<Vec<Value>> = rows.iter().skip(offset).cloned().collect();
        let mut kept = available.len();
        loop {
            let remaining = total.saturating_sub(offset + kept);
            let table = Value::Table {
                fields: fields.to_vec(),
                rows: available[..kept].to_vec(),
            };
            let mut text = self.formatted(title, &table);
            if remaining > 0 {
                text.push_str(&self.footer(remaining, self.page));
            }
            if self.fits(&text) || kept == 0 {
                if kept == 0 && remaining == 0 {
                    return (text, 0);
                }
                if !self.fits(&text) && kept == 0 {
                    // Budget minúsculo: devolve só o rodapé encodado.
                    return (self.footer(remaining.max(1), self.page), 0);
                }
                return (text, kept);
            }
            kept -= 1;
        }
    }

    fn fit_table(&self, title: &str, fields: &[String], rows: &[Vec<Value>]) -> String {
        let total = rows.len();
        let (_, per_page) = self.trim_table(title, fields, rows, 0);
        let per_page = per_page.max(1);
        let offset = (self.page - 1) * per_page;
        if offset >= total {
            let table = Value::Table {
                fields: fields.to_vec(),
                rows: Vec::new(),
            };
            return self.formatted(title, &table);
        }
        self.trim_table(title, fields, rows, offset).0
    }

    fn fit_map(&self, title: &str, items: &[(String, Value)]) -> String {
        let Some((index, fields, rows)) = items.iter().enumerate().find_map(|(i, (_, v))| {
            if let Value::Table { fields, rows } = v {
                Some((i, fields.clone(), rows.clone()))
            } else {
                None
            }
        }) else {
            return self.formatted(title, &Value::Map(items.to_vec()));
        };
        let total = rows.len();
        let render = |kept: usize| -> (String, usize) {
            let remaining = total - kept;
            let mut copy = items.to_vec();
            copy[index] = (
                items[index].0.clone(),
                Value::Table {
                    fields: fields.clone(),
                    rows: rows[..kept].to_vec(),
                },
            );
            if remaining > 0 {
                copy.push(("truncated".into(), Value::Bool(true)));
                copy.push(("remaining".into(), Value::i(remaining as i64)));
                copy.push(("cursor".into(), Value::i((self.page + 1) as i64)));
                copy.push((
                    "hint".into(),
                    Value::s(format!(
                        "+{remaining} itens (--full ou --page {})",
                        self.page + 1
                    )),
                ));
            }
            (self.formatted(title, &Value::Map(copy)), kept)
        };
        let (_, per_page) = {
            let mut kept = total;
            loop {
                let (text, _) = render(kept);
                if self.fits(&text) || kept == 0 {
                    break (text, kept);
                }
                kept -= 1;
            }
        };
        let per_page = per_page.max(1);
        let offset = (self.page - 1) * per_page;
        if offset >= total {
            let mut copy = items.to_vec();
            copy[index] = (
                items[index].0.clone(),
                Value::Table {
                    fields,
                    rows: Vec::new(),
                },
            );
            return self.formatted(title, &Value::Map(copy));
        }
        let available = total - offset;
        let mut kept = available.min(per_page);
        loop {
            let remaining = total.saturating_sub(offset + kept);
            let mut copy = items.to_vec();
            copy[index] = (
                items[index].0.clone(),
                Value::Table {
                    fields: fields.clone(),
                    rows: rows[offset..offset + kept].to_vec(),
                },
            );
            if remaining > 0 {
                copy.push(("truncated".into(), Value::Bool(true)));
                copy.push(("remaining".into(), Value::i(remaining as i64)));
                copy.push(("cursor".into(), Value::i((self.page + 1) as i64)));
                copy.push((
                    "hint".into(),
                    Value::s(format!(
                        "+{remaining} itens (--full ou --page {})",
                        self.page + 1
                    )),
                ));
            }
            let text = self.formatted(title, &Value::Map(copy));
            if self.fits(&text) || kept == 0 {
                return text;
            }
            kept -= 1;
        }
    }
}

impl Formatter for BudgetFormatter {
    fn name(&self) -> &'static str {
        self.inner.name()
    }

    fn format(&self, title: &str, value: &Value) -> String {
        let raw = self.formatted(title, value);
        if self.full || self.fits(&raw) {
            return raw;
        }
        match value {
            Value::Table { fields, rows } => self.fit_table(title, fields, rows),
            Value::Map(items) => self.fit_map(title, items),
            _ => raw,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fmt_toon::Toon;

    #[test]
    fn truncates_with_count_and_paginates() {
        let fmt = BudgetFormatter::new(Box::new(Toon), 40, false, 1);
        let table = Value::table(
            vec!["id".into(), "name".into()],
            (0..20)
                .map(|i| vec![Value::i(i), Value::s(format!("entity_{i}"))])
                .collect(),
        );
        let text = fmt.format("entities", &table);
        assert!(token_estimate(&text) <= 40, "texto: {text}");
        assert!(text.contains("entities["), "{text}");
        assert!(text.contains("truncated: true"), "{text}");
        assert!(text.contains("itens (--full ou --page 2)"), "{text}");
        let fmt2 = BudgetFormatter::new(Box::new(Toon), 40, false, 2);
        let text2 = fmt2.format("entities", &table);
        assert_ne!(text, text2);
        assert!(token_estimate(&text2) <= 40);
        let full = BudgetFormatter::new(Box::new(Toon), 40, true, 1);
        assert_eq!(full.format("entities", &table).lines().count(), 21);
    }
}
