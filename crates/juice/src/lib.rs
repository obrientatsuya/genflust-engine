//! Juice opcional (ENGINE_VISION2 §7.1 / §6.2): shake, hitstop, slow-mo,
//! flash, tween, squash, partículas e efeitos VFX TOML em Rust (batch,
//! determinístico). A API Luau continua simples (`juice.fx`, `juice.shake`).
pub mod curve;
mod ease;
mod effects;
mod juice_state;
mod types;
pub mod vfx_io;
pub mod vfx_particle;
pub mod vfx_preview;
mod vfx_runtime;
pub mod vfx_schema;
pub mod vfx_validate;

pub use curve::{Curve, Keyframe, SUPPORTED_EASINGS, ease_value};
pub use ease::normalize_ease_pub;
pub use juice_state::squash_of;
pub use types::{
    ActiveEmitter, ActiveSound, Flash, FloatingNumber, JuiceSnapshot, Particle, Shake, SlowMo,
    Squash, Trail, TrailPoint, Tween,
};
pub use vfx_io::{
    default_vfx_text, dependency_errors, fnv1a, fx_references, load_vfx_dir, load_vfx_file,
    load_vfx_text, render_vfx, vfx_revision,
};
pub use vfx_particle::{hash_unit, spawn_doc_particle, spawn_emission};
pub use vfx_preview::{Cost, PreviewFrame, VfxPreviewSim, effect_duration};
pub use vfx_schema::{
    ALLOWED_TWEEN_PROPERTIES, EmitterSpec, Gradient, GradientPolicy, MAX_EMITTERS,
    MAX_GRADIENT_COLORS, ScreenKind, ScreenSpec, Shape, SoundSpec, TimeDomain, TweenSpec,
    VFX_SCHEMA, VfxDoc,
};
pub use vfx_validate::{
    VfxDependencies, valid_name, validate_emitter, validate_screen, validate_tween, vfx_err,
};

use std::collections::BTreeMap;

pub use crate::vfx_runtime::JuiceStep;

use api::EngineError;
use ecs::World;
use serde::{Deserialize, Serialize};

pub const MAX_PARTICLES: usize = 512;
pub const MAX_TWEENS: usize = 128;
pub const MAX_ACTIVE_VFX: usize = 16;
pub const MAX_TRAILS: usize = 32;
pub const MAX_NUMBERS: usize = 32;
pub const MAX_TRAIL_POINTS: usize = 12;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Juice {
    pub shake: Option<Shake>,
    pub hitstop: f32,
    pub tweens: Vec<Tween>,
    pub particles: Vec<Particle>,
    pub squash: Vec<Squash>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flash: Option<Flash>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slowmo: Option<SlowMo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active: Vec<ActiveEmitter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_sounds: Vec<ActiveSound>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub dropped_particles: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trails: Vec<Trail>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub numbers: Vec<FloatingNumber>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub effects: BTreeMap<String, VfxDoc>,
    #[serde(skip)]
    pub audio_available: bool,
    #[serde(skip)]
    pub sound_queue: Vec<(String, f32)>,
    #[serde(skip)]
    pub trigger_counter: u64,
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}

impl Default for Juice {
    fn default() -> Self {
        Self::new()
    }
}

impl Juice {
    pub fn new() -> Self {
        Self {
            shake: None,
            hitstop: 0.0,
            tweens: Vec::with_capacity(MAX_TWEENS),
            particles: Vec::with_capacity(MAX_PARTICLES),
            squash: Vec::with_capacity(MAX_TWEENS),
            flash: None,
            slowmo: None,
            active: Vec::with_capacity(MAX_ACTIVE_VFX),
            pending_sounds: Vec::new(),
            dropped_particles: 0,
            trails: Vec::with_capacity(MAX_TRAILS),
            numbers: Vec::with_capacity(MAX_NUMBERS),
            effects: BTreeMap::new(),
            audio_available: false,
            sound_queue: Vec::new(),
            trigger_counter: 0,
        }
    }

    /// Instala a biblioteca de efeitos TOML (`vfx/*.toml`) neste runtime.
    pub fn set_effects(&mut self, effects: BTreeMap<String, VfxDoc>) {
        self.effects = effects;
    }

    pub fn set_audio_available(&mut self, available: bool) {
        self.audio_available = available;
    }

    pub fn take_sounds(&mut self) -> Vec<(String, f32)> {
        std::mem::take(&mut self.sound_queue)
    }

    pub fn shake(&mut self, amp: f32, duration: f32) {
        let amp = amp.clamp(0.0, 64.0);
        let duration = duration.clamp(0.0, 10.0);
        if amp <= 0.0 || duration <= 0.0 {
            self.shake = None;
            return;
        }
        self.shake = Some(Shake {
            amp,
            remaining: duration,
            total: duration,
            curve: None,
        });
    }

    pub fn hitstop(&mut self, duration: f32) {
        self.hitstop = duration.clamp(0.0, 2.0);
    }

    pub fn hitstop_active(&self) -> bool {
        self.hitstop > 0.0
    }

    pub fn flash(&mut self, color: u8, amplitude: f32, duration: f32, curve: Option<Curve>) {
        self.flash = Some(Flash {
            color: color.min(31),
            amplitude: amplitude.clamp(0.0, 1.0),
            remaining: duration.clamp(0.0, 10.0),
            total: duration.clamp(0.0, 10.0),
            curve,
        });
    }

    pub fn slowmo(&mut self, factor: f32, duration: f32) {
        let factor = factor.clamp(0.1, 0.9);
        self.slowmo = Some(SlowMo {
            factor,
            remaining: duration.clamp(0.0, 10.0),
            total: duration.clamp(0.0, 10.0),
            accum: 0.0,
        });
    }

    pub fn tween(
        &mut self,
        entity: u64,
        key: &str,
        to: f64,
        duration: f32,
        ease: &str,
    ) -> Result<(), EngineError> {
        if !to.is_finite() || !duration.is_finite() || duration <= 0.0 {
            return Err(EngineError::new(
                "E147",
                "requires finite target and duration (>0)",
                "use juice.tween(e, \"hp\", 10, 0.3, \"out\")",
            ));
        }
        if self.tweens.len() >= MAX_TWEENS {
            self.tweens.remove(0);
        }
        self.tweens.push(Tween {
            entity,
            key: key.to_string(),
            from: None,
            to,
            elapsed: 0.0,
            duration: duration.min(10.0),
            ease: normalize_ease_pub(ease),
        });
        Ok(())
    }

    pub fn squash(&mut self, entity: u64, sx: f32, sy: f32) {
        if self.squash.len() >= MAX_TWEENS {
            self.squash.remove(0);
        }
        self.squash.push(Squash {
            entity,
            sx: sx.clamp(0.1, 4.0),
            sy: sy.clamp(0.1, 4.0),
            remaining: 0.18,
        });
    }

    /// `burst` determinístico embutido (sem RNG da simulação).
    pub fn burst(&mut self, x: f32, y: f32, kind: &str, count: u32) {
        let count = count.min(64) as usize;
        const DIRS: [(f32, f32); 8] = [
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 0.0),
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
        ];
        for i in 0..count {
            let (dx, dy) = DIRS[i % DIRS.len()];
            let speed = 18.0 + (i % 5) as f32 * 6.0;
            let color = match kind {
                "spark" => 11,
                "hit" => 8,
                "dust" => 5,
                _ => 10,
            };
            let life = 0.25 + (i % 3) as f32 * 0.05;
            self.push_particle(Particle::basic(
                x,
                y,
                dx * speed,
                dy * speed,
                life,
                color,
                kind,
            ));
        }
    }

    pub(crate) fn push_particle(&mut self, particle: Particle) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.remove(0);
            self.dropped_particles = self.dropped_particles.saturating_add(1);
        }
        self.particles.push(particle);
    }

    /// Efeito nomeado: TOML em `vfx/` tem precedência; senão embutidos.
    pub fn fx(&mut self, name: &str, x: f32, y: f32) -> Result<(), EngineError> {
        if let Some(effect) = self.effects.get(name).cloned() {
            return self.trigger_effect(&effect, x, y);
        }
        match name {
            "explosion" => {
                self.burst(x, y, "spark", 18);
                self.shake(3.0, 0.22);
                self.hitstop(0.04);
            }
            "hit" => {
                self.burst(x, y, "hit", 8);
                self.shake(1.5, 0.12);
            }
            "dust" => self.burst(x, y, "dust", 10),
            other => {
                return Err(EngineError::new(
                    "E147",
                    format!("unknown VFX effect: {other}"),
                    "use explosion|hit|dust or register the effect in vfx/<name>.toml",
                ));
            }
        }
        Ok(())
    }

    /// Atualiza tweens/partículas/efeitos; nunca altera o RNG da simulação.
    pub fn step(&mut self, dt: f32, world: &mut World) {
        let _ = self.step_mode(dt, world);
    }

    /// Como `step`, devolvendo se o tick de simulação deve ser pulado
    /// (hitstop/slow-mo — domínio de simulação identificado no editor).
    pub fn step_mode(&mut self, dt: f32, world: &mut World) -> JuiceStep {
        crate::vfx_runtime::step_mode(self, dt, world)
    }
}
