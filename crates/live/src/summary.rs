//! Resumo estruturado do Live View (R12): feed, efeitos, métricas, timeline,
//! painéis plugáveis e som — sempre via `Value`/Formatter.
use api::Value;

use crate::LiveView;

impl LiveView {
    pub fn panels_value(&self) -> Value {
        let mut rows = Vec::new();
        for (panel_id, lines) in self.registry.render_panels(&self.context) {
            for line in lines {
                rows.push(vec![
                    Value::s(panel_id.clone()),
                    Value::s(line.role),
                    Value::s(line.icon),
                    Value::s(format!("{} · {}", panel_id, line.title)),
                    Value::s(line.detail),
                    Value::i(line.tick as i64),
                ]);
            }
        }
        Value::table(
            vec![
                "panel".into(),
                "role".into(),
                "icon".into(),
                "title".into(),
                "detail".into(),
                "tick".into(),
            ],
            rows,
        )
    }

    /// Resumo estruturado para `engine live` (via Formatter, R12).
    pub fn summary_value_extra(&self, extra: Vec<(String, Value)>) -> Value {
        let mut items = match self.summary_value() {
            Value::Map(items) => items,
            other => vec![("value".into(), other)],
        };
        items.extend(extra);
        Value::map(items)
    }

    pub fn summary_value(&self) -> Value {
        let feed = Value::table(
            vec![
                "seq".into(),
                "tick".into(),
                "kind".into(),
                "role".into(),
                "color".into(),
                "label".into(),
                "icon".into(),
                "category".into(),
            ],
            self.feed
                .iter()
                .map(|item| {
                    vec![
                        Value::i(item.sequence as i64),
                        Value::i(item.tick as i64),
                        Value::s(&item.kind),
                        Value::s(item.role),
                        Value::i(item.color as i64),
                        Value::s(&item.label),
                        Value::s(item.icon),
                        Value::s(item.category),
                    ]
                })
                .collect(),
        );
        let effects = Value::table(
            vec![
                "kind".into(),
                "role".into(),
                "color".into(),
                "remaining_ms".into(),
                "shake".into(),
                "icon".into(),
            ],
            self.effects
                .iter()
                .map(|effect| {
                    vec![
                        Value::s(&effect.kind),
                        Value::s(effect.role),
                        Value::i(effect.color as i64),
                        Value::i(effect.remaining_ms as i64),
                        Value::Bool(effect.shake),
                        Value::s(effect.icon),
                    ]
                })
                .collect(),
        );
        let timeline = self.timeline.page_value(None, 2, 1, 16);
        let sound = Value::map(vec![
            ("enabled".into(), Value::Bool(self.sound.enabled)),
            ("played".into(), Value::i(self.sound.played.len() as i64)),
            ("dropped".into(), Value::i(self.sound.dropped as i64)),
            ("active".into(), Value::i(self.sound.active.len() as i64)),
        ]);
        let mut all_warnings = self.theme_warnings.clone();
        all_warnings.extend(self.registry.diagnostics.iter().cloned());
        let warnings = Value::table(
            vec!["warning".into()],
            all_warnings.iter().map(|w| vec![Value::s(w)]).collect(),
        );
        Value::map(vec![
            ("warnings".into(), warnings),
            ("theme".into(), Value::s(&self.theme.name)),
            ("font".into(), Value::s(&self.theme.font)),
            ("calm".into(), Value::Bool(self.calm)),
            ("feed".into(), feed),
            ("effects".into(), effects),
            ("metrics".into(), self.metrics.summary_value()),
            ("timeline".into(), timeline),
            ("panels".into(), self.panels_value()),
            ("sound".into(), sound),
            ("processed".into(), Value::i(self.processed as i64)),
        ])
    }
}
