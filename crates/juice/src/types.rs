use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shake {
    pub amp: f32,
    pub remaining: f32,
    pub total: f32,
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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Squash {
    pub entity: u64,
    pub sx: f32,
    pub sy: f32,
    pub remaining: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct JuiceSnapshot {
    pub shake: Option<Shake>,
    pub hitstop: f32,
    pub tweens: Vec<Tween>,
    pub particles: Vec<Particle>,
    pub squash: Vec<Squash>,
}

impl JuiceSnapshot {
    pub fn is_empty(&self) -> bool {
        self.shake.is_none()
            && self.hitstop == 0.0
            && self.tweens.is_empty()
            && self.particles.is_empty()
            && self.squash.is_empty()
    }
}
