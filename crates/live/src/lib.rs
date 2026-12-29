//! Agent Live View (ENGINE_VISION2 §7.2 / ENG-08): assina apenas o barramento
//! de observação, transforma eventos em feedback semântico (cor + ícone),
//! mantém métricas/combos reais, timeline limitada, painéis/efeitos plugáveis
//! e som opcional.
pub mod agent;
mod builtin_plugins;
mod dashboard_font;
mod metrics;
mod palette;
mod plugins;
pub mod render;
mod render_aside;
mod render_draw;
mod render_panels;
mod sound;
pub mod spec;
mod summary;
mod theme;
mod theme_parse;
pub mod timelapse;
mod timeline;
pub use builtin_plugins::{ActivityPanel, DataFx, DataPanel, SemanticFx, TaskPanel};
pub use metrics::LiveMetrics;
// Seam do contrato UI (secao 3): testes e plugins leem a tabela de 32 indices.
pub use palette::LIVE_PALETTE;
pub use plugins::LiveRegistry;
pub use sound::{LiveSound, MAX_VOICES, SoundCue};
pub use spec::{Category, Spec, icon_for_role, spec};
pub use theme::{FONTS, PALETTE_SIZE, Role, Theme};
pub use timeline::{
    MAX_TIMELINE, SelectedEvent, Timeline, TimelineEvent, TimelinePage, TimelineRow,
};

use std::collections::VecDeque;

use api::{FxSignal, ObservationEvent, PanelContext};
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
    pub icon: &'static str,
    pub category: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    pub kind: String,
    pub role: &'static str,
    pub color: u8,
    pub remaining_ms: u32,
    pub duration_ms: u32,
    pub shake: bool,
    pub icon: &'static str,
}

pub struct LiveView {
    pub(crate) theme: Theme,
    pub(crate) calm: bool,
    pub(crate) feed: VecDeque<FeedItem>,
    pub(crate) effects: Vec<Effect>,
    pub metrics: LiveMetrics,
    pub timeline: Timeline,
    pub sound: LiveSound,
    pub registry: LiveRegistry,
    pub theme_warnings: Vec<String>,
    pub context: PanelContext,
    pub(crate) processed: u64,
}

impl LiveView {
    pub fn new(theme: Theme, calm: bool) -> Self {
        Self::with_registry(theme, calm, LiveRegistry::builtin(), Vec::new())
    }

    pub fn with_registry(
        theme: Theme,
        calm: bool,
        registry: LiveRegistry,
        theme_warnings: Vec<String>,
    ) -> Self {
        Self {
            theme,
            calm,
            feed: VecDeque::with_capacity(MAX_FEED),
            effects: Vec::with_capacity(MAX_EFFECTS),
            metrics: LiveMetrics::default(),
            timeline: Timeline::default(),
            sound: LiveSound::new(false),
            registry,
            theme_warnings,
            context: PanelContext {
                theme: String::new(),
                calm,
                tick: 0,
                task: String::new(),
                revision: String::new(),
            },
            processed: 0,
        }
    }

    pub fn with_sound(mut self, enabled: bool) -> Self {
        self.sound.set_enabled(enabled);
        self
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

    pub fn processed_events(&self) -> u64 {
        self.processed
    }

    pub fn set_theme(&mut self, theme: Theme, warnings: Vec<String>) {
        self.theme = theme;
        self.theme_warnings = warnings;
    }

    pub fn set_context(&mut self, task: &str, revision: &str, tick: u64) {
        self.context.theme = self.theme.name.clone();
        self.context.calm = self.calm;
        self.context.task = task.to_string();
        self.context.revision = revision.to_string();
        self.context.tick = tick;
    }

    /// Consome um evento do barramento; todo evento entra na timeline e nos
    /// contadores, e categorias conhecidas geram feedback visual.
    pub fn on_event(&mut self, event: &Event) -> bool {
        let observed = ObservationEvent {
            kind: event.kind.clone(),
            tick: event.tick,
            origin: event.origin.clone(),
            sequence: event.sequence,
            payload: event.payload.clone(),
        };
        self.on_observation(&observed)
    }

    pub fn on_observation(&mut self, event: &ObservationEvent) -> bool {
        if !crate::spec::is_known(&event.kind) {
            return false;
        }
        self.processed += 1;
        self.context.tick = self.context.tick.max(event.tick);
        self.metrics.on_event(event);
        self.timeline
            .push(TimelineEvent::from_event(event, &self.theme));
        self.registry.on_event(event);

        let spec = spec(&event.kind);
        let color = self.theme.color(spec.role);
        let duration_ms = self.effect_duration(spec.duration_ms, spec.motion);
        let item = FeedItem {
            sequence: event.sequence,
            tick: event.tick,
            kind: event.kind.clone(),
            role: spec.role.as_str(),
            color,
            label: crate::spec::label_for(event),
            icon: spec.icon,
            category: spec.category.label(),
        };
        if self.feed.len() == MAX_FEED {
            self.feed.pop_front();
        }
        self.feed.push_back(item);
        self.push_effect(Effect {
            kind: event.kind.clone(),
            role: spec.role.as_str(),
            color,
            remaining_ms: duration_ms,
            duration_ms,
            shake: spec.motion && spec.role == Role::Error && !self.calm,
            icon: spec.icon,
        });
        let signals = self.registry.fx_signals(event);
        for signal in signals {
            self.push_signal(&signal);
        }
        if self.sound.enabled {
            self.sound.on_role(spec.role);
        }
        true
    }

    fn effect_duration(&self, base: u32, motion: bool) -> u32 {
        let intensity = self.theme.intensity;
        let cap = if self.calm || intensity == 0 || !motion {
            CALM_EFFECT_MS
        } else {
            MAX_EFFECT_MS
        };
        let scaled = if intensity <= 1 {
            base.min(CALM_EFFECT_MS)
        } else {
            base
        };
        scaled.min(cap).max(1)
    }

    fn push_signal(&mut self, signal: &FxSignal) {
        let role = parse_role_label(signal.role);
        let color = role
            .map(|r| self.theme.color(r))
            .unwrap_or(signal.color.min(31));
        let duration = self.effect_duration(signal.duration_ms, signal.motion);
        self.push_effect(Effect {
            kind: format!("plugin:{}", signal.role),
            role: signal.role,
            color,
            remaining_ms: duration,
            duration_ms: duration,
            shake: signal.shake && !self.calm,
            icon: signal.icon,
        });
    }

    fn push_effect(&mut self, effect: Effect) {
        if self.effects.len() == MAX_EFFECTS {
            self.effects.remove(0);
        }
        self.effects.push(effect);
    }

    /// Avança o relógio do feed (ms); efeitos expiram (curtos, ≤400ms).
    pub fn tick_ms(&mut self, dt_ms: u32) {
        for effect in &mut self.effects {
            effect.remaining_ms = effect.remaining_ms.saturating_sub(dt_ms);
        }
        self.effects.retain(|effect| effect.remaining_ms > 0);
        self.registry.tick(dt_ms);
        self.sound.tick_ms(dt_ms);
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
}

fn parse_role_label(role: &str) -> Option<Role> {
    match role {
        "ok" => Some(Role::Ok),
        "error" => Some(Role::Error),
        "change" => Some(Role::Change),
        "new" => Some(Role::New),
        _ => None,
    }
}

fn put(fb: &mut Framebuffer, x: usize, y: usize, color: u8) {
    fb.set(x as i32, y as i32, color);
}
