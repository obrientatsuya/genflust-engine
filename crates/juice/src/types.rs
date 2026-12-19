use serde::{Deserialize, Serialize};

use crate::curve::Curve;
use crate::vfx_schema::Curves;

fn default_size() -> f32 {
    2.0
}

fn default_alpha() -> f32 {
    1.0
}

fn default_gravity() -> f32 {
    90.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shake {
    pub amp: f32,
    pub remaining: f32,
    pub total: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve: Option<Curve>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tween {
    pub entity: u64,
    pub key: String,
    pub from: Option<f64>,
    pub to: f64,
    pub elapsed: f32,
    pub duration: f32,
    pub ease: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub total: f32,
    pub color: u8,
    pub kind: String,
    #[serde(default = "default_size")]
    pub size: f32,
    #[serde(default = "default_alpha")]
    pub alpha: f32,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default)]
    pub spin: f32,
    #[serde(default = "default_gravity")]
    pub gravity: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curves: Option<Curves>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gradient: Vec<u8>,
}

impl Particle {
    pub fn basic(x: f32, y: f32, vx: f32, vy: f32, life: f32, color: u8, kind: &str) -> Self {
        Self {
            x,
            y,
            vx,
            vy,
            life,
            total: life,
            color,
            kind: kind.to_string(),
            size: default_size(),
            alpha: 1.0,
            rotation: 0.0,
            spin: 0.0,
            gravity: default_gravity(),
            curves: None,
            gradient: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Squash {
    pub entity: u64,
    pub sx: f32,
    pub sy: f32,
    pub remaining: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Flash {
    pub color: u8,
    pub amplitude: f32,
    pub remaining: f32,
    pub total: f32,
    pub curve: Option<Curve>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlowMo {
    pub factor: f32,
    pub remaining: f32,
    pub total: f32,
    pub accum: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveSound {
    pub name: String,
    pub volume: f32,
    pub remaining: f32,
}

/// Emissor contínuo ativo no runtime (serializa no snapshot).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveEmitter {
    pub effect: String,
    pub emitter_index: usize,
    pub origin: [f32; 2],
    pub seed: u64,
    pub elapsed: f32,
    pub accumulator: f32,
    pub emitted: u32,
    pub burst_done: bool,
    pub screen_done: bool,
    pub sound_done: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrailPoint {
    pub x: f32,
    pub y: f32,
    pub remaining: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trail {
    pub entity: u64,
    pub color: u8,
    pub remaining: f32,
    pub points: Vec<TrailPoint>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FloatingNumber {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: u8,
    pub remaining: f32,
    pub total: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct JuiceSnapshot {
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
}

fn is_zero(v: &u64) -> bool {
    *v == 0
}

impl JuiceSnapshot {
    pub fn is_empty(&self) -> bool {
        self.shake.is_none()
            && self.hitstop == 0.0
            && self.tweens.is_empty()
            && self.particles.is_empty()
            && self.squash.is_empty()
            && self.flash.is_none()
            && self.slowmo.is_none()
            && self.active.is_empty()
            && self.pending_sounds.is_empty()
            && self.dropped_particles == 0
            && self.trails.is_empty()
            && self.numbers.is_empty()
    }
}
