//! Timeline por frame do Live View (ENG-08-06): histórico limitado, filtro
//! por categoria sem perder sequência, paginação e agregação por zoom.
use std::collections::VecDeque;

use api::{ObservationEvent, Value};

use crate::spec::{Category, entity_of, evidence_of, label_for, spec};
use crate::theme::Theme;

pub const MAX_TIMELINE: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineEvent {
    pub sequence: u64,
    pub tick: u64,
    pub kind: String,
    pub category: Category,
    pub role: &'static str,
    pub icon: &'static str,
    pub color: u8,
    pub label: String,
    pub entity: Option<String>,
    pub evidence: String,
}

impl TimelineEvent {
    pub fn from_event(event: &ObservationEvent, theme: &Theme) -> Self {
        let spec = spec(&event.kind);
        Self {
            sequence: event.sequence,
            tick: event.tick,
            kind: event.kind.clone(),
            category: spec.category,
            role: spec.role.as_str(),
            icon: spec.icon,
            color: theme.color(spec.role),
            label: label_for(event),
            entity: entity_of(event),
            evidence: evidence_of(event),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timeline {
    events: VecDeque<TimelineEvent>,
    capacity: usize,
    dropped: u64,
}

impl Default for Timeline {
    fn default() -> Self {
        Self::with_capacity(MAX_TIMELINE)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineRow {
    pub sequence: u64,
    pub tick: u64,
    pub category: &'static str,
    pub role: &'static str,
    pub icon: &'static str,
    pub count: usize,
    pub aggregated: bool,
    pub entity: String,
    pub label: String,
    pub evidence: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelinePage {
    pub rows: Vec<TimelineRow>,
    pub page: usize,
    pub page_size: usize,
    pub total: usize,
    pub has_more: bool,
    pub dropped: u64,
}

impl Timeline {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            events: VecDeque::with_capacity(capacity.clamp(1, 4096)),
            capacity: capacity.clamp(1, 4096),
            dropped: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    pub fn push(&mut self, event: TimelineEvent) {
        if self.events.len() >= self.capacity {
            self.events.pop_front();
            self.dropped += 1;
        }
        self.events.push_back(event);
    }

    pub fn events(&self) -> impl Iterator<Item = &TimelineEvent> {
        self.events.iter()
    }

    pub fn select(&self, sequence: u64) -> Option<SelectedEvent> {
        let event = self.events.iter().find(|e| e.sequence == sequence)?.clone();
        let related = self
            .events
            .iter()
            .filter(|e| e.tick == event.tick && e.sequence != event.sequence)
            .cloned()
            .collect();
        Some(SelectedEvent { event, related })
    }

    /// Zoom: 0 = agregado por tick/categoria; 1 = um por tick; 2 = eventos.
    /// Sempre com indicação explícita de agregação.
    pub fn page(
        &self,
        filter: Option<Category>,
        zoom: u8,
        page: usize,
        page_size: usize,
    ) -> TimelinePage {
        let page = page.max(1);
        let page_size = page_size.max(1);
        let filtered: Vec<&TimelineEvent> = self
            .events
            .iter()
            .filter(|e| filter.is_none_or(|c| e.category == c))
            .collect();
        let total = filtered.len();
        let mut rows: Vec<TimelineRow> = Vec::new();
        if zoom == 2 {
            rows.extend(filtered.iter().map(|e| TimelineRow {
                sequence: e.sequence,
                tick: e.tick,
                category: e.category.label(),
                role: e.role,
                icon: e.icon,
                count: 1,
                aggregated: false,
                entity: e.entity.clone().unwrap_or_default(),
                label: e.label.clone(),
                evidence: e.evidence.clone(),
            }));
        } else {
            // Agrupa por tick (zoom 1) ou tick+categoria (zoom 0) preservando ordem.
            type Grouped<'a> = ((u64, Option<&'static str>), Vec<&'a TimelineEvent>);
            let mut grouped: Vec<Grouped<'_>> = Vec::new();
            for event in filtered {
                let key = (
                    event.tick,
                    if zoom == 0 {
                        Some(event.category.label())
                    } else {
                        None
                    },
                );
                if let Some((last_key, bucket)) = grouped.last_mut()
                    && *last_key == key
                {
                    bucket.push(event);
                } else {
                    grouped.push((key, vec![event]));
                }
            }
            for (_, bucket) in grouped {
                let last = bucket[bucket.len() - 1];
                let first = bucket[0];
                let aggregated = bucket.len() > 1;
                let label = if aggregated {
                    format!("{} evento(s) · última: {}", bucket.len(), last.label)
                } else {
                    last.label.clone()
                };
                rows.push(TimelineRow {
                    sequence: first.sequence,
                    tick: first.tick,
                    category: if zoom == 0 {
                        first.category.label()
                    } else {
                        "mixed"
                    },
                    role: last.role,
                    icon: last.icon,
                    count: bucket.len(),
                    aggregated,
                    entity: last.entity.clone().unwrap_or_default(),
                    label,
                    evidence: if aggregated {
                        format!("{}..{} {}", first.sequence, last.sequence, last.evidence)
                    } else {
                        last.evidence.clone()
                    },
                });
            }
        }
        let offset = (page - 1).saturating_mul(page_size);
        let page_rows: Vec<TimelineRow> = rows.into_iter().skip(offset).take(page_size).collect();
        let seen = offset + page_rows.len();
        TimelinePage {
            rows: page_rows,
            page,
            page_size,
            total,
            has_more: seen < total,
            dropped: self.dropped,
        }
    }

    pub fn page_value(
        &self,
        filter: Option<Category>,
        zoom: u8,
        page: usize,
        page_size: usize,
    ) -> Value {
        let page = self.page(filter, zoom, page, page_size);
        let table = Value::table(
            vec![
                "seq".into(),
                "tick".into(),
                "category".into(),
                "role".into(),
                "icon".into(),
                "count".into(),
                "aggregated".into(),
                "entity".into(),
                "label".into(),
                "evidence".into(),
            ],
            page.rows
                .iter()
                .map(|row| {
                    vec![
                        Value::i(row.sequence as i64),
                        Value::i(row.tick as i64),
                        Value::s(row.category),
                        Value::s(row.role),
                        Value::s(row.icon),
                        Value::i(row.count as i64),
                        Value::Bool(row.aggregated),
                        Value::s(&row.entity),
                        Value::s(&row.label),
                        Value::s(&row.evidence),
                    ]
                })
                .collect(),
        );
        Value::map(vec![
            ("rows".into(), table),
            ("page".into(), Value::i(page.page as i64)),
            ("page_size".into(), Value::i(page.page_size as i64)),
            ("total".into(), Value::i(page.total as i64)),
            ("has_more".into(), Value::Bool(page.has_more)),
            ("dropped".into(), Value::i(page.dropped as i64)),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedEvent {
    pub event: TimelineEvent,
    pub related: Vec<TimelineEvent>,
}
