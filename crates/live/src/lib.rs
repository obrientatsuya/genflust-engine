//! Agent Live View MVP (ENGINE_VISION2 §7.2): assina apenas o barramento de
//! observação (`events`), transforma eventos em feedback com cor semântica
//! fixa e efeitos curtos (≤400ms) desenhados só na moldura — nunca cobre a
//! área do jogo (R9). Plugável/desligável; em `--calm` reduz movimento.

mod theme;

pub use theme::{PALETTE_SIZE, Role, Theme};

use std::collections::VecDeque;

use api::Value;
use events::Event;
use gfx::Framebuffer;

pub const MAX_FEED: usize = 8;
pub const MAX_EFFECTS: usize = 8;
pub const MAX_EFFECT_MS: u32 = 400;
pub const CALM_EFFECT_MS: u32 = 160;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedItem {
    pub sequence: u64,
    pub tick: u64,
    pub kind: String,
    pub role: &'static str,
    pub color: u8,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    pub kind: String,
    pub role: &'static str,
    pub color: u8,
    pub remaining_ms: u32,
    pub duration_ms: u32,
    pub shake: bool,
}

/// Mapeamento único evento→feedback (mesma linguagem visual para todos).
struct Spec {
    role: Role,
    duration_ms: u32,
    motion: bool,
}

fn spec(kind: &str) -> Option<Spec> {
    let s = |role, duration_ms, motion| {
        Some(Spec {
            role,
            duration_ms,
            motion,
        })
    };
    match kind {
        "file_changed" => s(Role::Change, 300, true),
        "reload" => s(Role::New, 380, true),
        "check_ok" => s(Role::Ok, 400, true),
        "check_fail" => s(Role::Error, 400, true),
        "test_pass" => s(Role::Ok, 400, true),
        "test_fail" => s(Role::Error, 400, true),
        "error" => s(Role::Error, 400, true),
        "missing_asset" | "sprite_missing" => s(Role::Change, 350, true),
        "entity_spawned" => s(Role::New, 300, true),
        "state_changed" => s(Role::Change, 220, false),
        "task_done" => s(Role::Ok, 400, true),
        "scene_changed" => s(Role::New, 320, true),
        _ => None,
    }
}

fn label_for(event: &Event) -> String {
    let detail = payload_field(&event.payload);
    match detail {
        Some(detail) => format!("{}: {detail}", event.kind),
        None => event.kind.clone(),
    }
}

fn payload_field(payload: &Value) -> Option<String> {
    let Value::Map(items) = payload else {
        return None;
    };
    for key in [
        "msg", "name", "file", "path", "mode", "error", "detail", "reason", "expected",
    ] {
        if let Some((_, value)) = items.iter().find(|(k, _)| k == key) {
            return match value {
                Value::Str(s) if !s.is_empty() => Some(s.clone()),
                Value::Int(i) => Some(i.to_string()),
                Value::Bool(b) => Some(b.to_string()),
                _ => None,
            };
        }
    }
    None
}

pub struct LiveView {
    theme: Theme,
    calm: bool,
    feed: VecDeque<FeedItem>,
    effects: Vec<Effect>,
}

impl LiveView {
    pub fn new(theme: Theme, calm: bool) -> Self {
        Self {
            theme,
            calm,
            feed: VecDeque::with_capacity(MAX_FEED),
            effects: Vec::with_capacity(MAX_EFFECTS),
        }
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    pub fn calm(&self) -> bool {
        self.calm
    }

    pub fn feed(&self) -> &VecDeque<FeedItem> {
        &self.feed
    }

    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }

    /// Consome um evento do barramento; eventos sem feedback retornam false.
    pub fn on_event(&mut self, event: &Event) -> bool {
        let Some(spec) = spec(&event.kind) else {
            return false;
        };
        let color = self.theme.color(spec.role);
        let duration_ms = if self.calm {
            spec.duration_ms.min(CALM_EFFECT_MS)
        } else {
            spec.duration_ms.min(MAX_EFFECT_MS)
        };
        let item = FeedItem {
            sequence: event.sequence,
            tick: event.tick,
            kind: event.kind.clone(),
            role: spec.role.as_str(),
            color,
            label: label_for(event),
        };
        if self.feed.len() == MAX_FEED {
            self.feed.pop_front();
        }
        self.feed.push_back(item);
        if self.effects.len() == MAX_EFFECTS {
            self.effects.remove(0);
        }
        self.effects.push(Effect {
            kind: event.kind.clone(),
            role: spec.role.as_str(),
            color,
            remaining_ms: duration_ms,
            duration_ms,
            shake: spec.motion && spec.role == Role::Error && !self.calm,
        });
        true
    }

    /// Avança o relógio do feed (ms); efeitos expiram (curtos, ≤400ms).
    pub fn tick_ms(&mut self, dt_ms: u32) {
        for effect in &mut self.effects {
            effect.remaining_ms = effect.remaining_ms.saturating_sub(dt_ms);
        }
        self.effects.retain(|effect| effect.remaining_ms > 0);
    }

    /// Cor da moldura: efeito mais recente ativo (nunca cobre o jogo).
    pub fn border_color(&self) -> Option<u8> {
        self.effects.last().map(|effect| effect.color)
    }

    /// Pinta apenas os pixels da moldura do framebuffer (1px); interior intacto.
    pub fn paint_border(&self, fb: &mut Framebuffer) {
        let Some(color) = self.border_color() else {
            return;
        };
        let (w, h) = (fb.width, fb.height);
        if w == 0 || h == 0 {
            return;
        }
        for x in 0..w {
            put(fb, x, 0, color);
            if h > 1 {
                put(fb, x, h - 1, color);
            }
        }
        for y in 0..h {
            put(fb, 0, y, color);
            if w > 1 {
                put(fb, w - 1, y, color);
            }
        }
    }

    /// Resumo estruturado para `engine live` (via Formatter, R12).
    pub fn summary_value(&self) -> Value {
        let feed = Value::table(
            vec![
                "seq".into(),
                "tick".into(),
                "kind".into(),
                "role".into(),
                "color".into(),
                "label".into(),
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
                    ]
                })
                .collect(),
        );
        Value::map(vec![
            ("theme".into(), Value::s(&self.theme.name)),
            ("calm".into(), Value::Bool(self.calm)),
            ("feed".into(), feed),
            ("effects".into(), effects),
        ])
    }
}

fn put(fb: &mut Framebuffer, x: usize, y: usize, color: u8) {
    fb.set(x as i32, y as i32, color);
}
