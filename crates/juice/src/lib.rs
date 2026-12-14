//! Juice opcional (ENGINE_VISION2 §7.1 / §9 fase 6): shake, hitstop, tween,
//! squash e partículas em Rust (batch, determinístico). A API Luau continua
//! simples (`juice.shake`, `juice.tween`); efeitos cosméticos não criam
//! entidades e não mexem no RNG da simulação.

mod ease;
mod types;

use ease::{ease, normalize_ease};
pub use types::{JuiceSnapshot, Particle, Shake, Squash, Tween};

use api::{Command, EngineError};
use ecs::{PropValue, World};
use serde::{Deserialize, Serialize};

pub const MAX_PARTICLES: usize = 512;
pub const MAX_TWEENS: usize = 128;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Juice {
    pub shake: Option<Shake>,
    pub hitstop: f32,
    pub tweens: Vec<Tween>,
    pub particles: Vec<Particle>,
    pub squash: Vec<Squash>,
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
            tweens: Vec::new(),
            particles: Vec::new(),
            squash: Vec::new(),
        }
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
        });
    }

    pub fn hitstop(&mut self, duration: f32) {
        self.hitstop = duration.clamp(0.0, 2.0);
    }

    pub fn hitstop_active(&self) -> bool {
        self.hitstop > 0.0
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
                "juice.tween exige alvo e duraÃƒÆ’Ã‚Â§ÃƒÆ’Ã‚Â£o finitos (>0)",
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
            ease: normalize_ease(ease),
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

    /// `burst` determinÃƒÆ’Ã‚Â­stico: sem RNG da simulaÃƒÆ’Ã‚Â§ÃƒÆ’Ã‚Â£o; ÃƒÆ’Ã‚Â¢ngulos fixos por ÃƒÆ’Ã‚Â­ndice.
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
            if self.particles.len() >= MAX_PARTICLES {
                self.particles.remove(0);
            }
            let (dx, dy) = DIRS[i % DIRS.len()];
            let speed = 18.0 + (i % 5) as f32 * 6.0;
            let color = match kind {
                "spark" => 11,
                "hit" => 8,
                "dust" => 5,
                _ => 10,
            };
            self.particles.push(Particle {
                x,
                y,
                vx: dx * speed,
                vy: dy * speed,
                life: 0.25 + (i % 3) as f32 * 0.05,
                total: 0.25 + (i % 3) as f32 * 0.05,
                color,
                kind: kind.to_string(),
            });
        }
    }

    /// Efeitos embutidos (dados): explosÃƒÆ’Ã‚Â£o, hit e poeira. Efeitos do editor
    /// de VFX por arquivo entram na fase 7; aqui o contrato deixa o nome estÃƒÆ’Ã‚Â¡vel.
    pub fn fx(&mut self, name: &str, x: f32, y: f32) -> Result<(), EngineError> {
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
                    format!("efeito de VFX desconhecido: {other}"),
                    "use explosion|hit|dust ou registre o efeito em vfx/<nome>.toml",
                ));
            }
        }
        Ok(())
    }

    /// Atualiza tweens/partÃƒÆ’Ã‚Â­culas e expira efeitos; nunca altera o RNG.
    pub fn step(&mut self, dt: f32, world: &mut World) {
        let dt = dt.max(0.0);
        if self.hitstop > 0.0 {
            self.hitstop = (self.hitstop - dt).max(0.0);
        }
        if let Some(shake) = self.shake.as_mut() {
            shake.remaining = (shake.remaining - dt).max(0.0);
        }
        if self.shake.as_ref().is_some_and(|s| s.remaining <= 0.0) {
            self.shake = None;
        }
        for tween in &mut self.tweens {
            tween.elapsed = (tween.elapsed + dt).min(tween.duration);
            let t = if tween.duration <= 0.0 {
                1.0
            } else {
                tween.elapsed / tween.duration
            };
            let current = world
                .props(ecs::EntityId::from_raw(tween.entity))
                .ok()
                .and_then(|p| p.get(&tween.key).and_then(PropValue::as_f64));
            let from = tween.from.or(current).unwrap_or(0.0);
            tween.from = Some(from);
            let value = from + (tween.to - from) * f64::from(ease(&tween.ease, t));
            world.set_prop(
                ecs::EntityId::from_raw(tween.entity),
                &tween.key,
                PropValue::Float(value),
            );
        }
        self.tweens.retain(|t| t.elapsed < t.duration);
        for particle in &mut self.particles {
            particle.x += particle.vx * dt;
            particle.y += particle.vy * dt;
            particle.vy += 90.0 * dt;
            particle.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        for squash in &mut self.squash {
            squash.remaining = (squash.remaining - dt).max(0.0);
        }
        self.squash.retain(|s| s.remaining > 0.0);
    }

    /// Acrescenta partÃƒÆ’Ã‚Â­culas e aplica shake aos comandos do frame.
    pub fn decorate(&self, commands: &mut Vec<Command>, frame: u64) {
        if let Some(shake) = &self.shake {
            let ratio = (shake.remaining / shake.total.max(f32::EPSILON)).clamp(0.0, 1.0);
            let amp = (shake.amp * ratio).round() as i32;
            let dx = match frame % 4 {
                0 => amp,
                1 => -amp / 2,
                2 => amp,
                _ => -amp,
            };
            let dy = match (frame / 2) % 4 {
                0 => -amp / 2,
                1 => amp,
                2 => -amp / 3,
                _ => amp / 2,
            };
            if dx != 0 || dy != 0 {
                for command in commands.iter_mut() {
                    shift(command, dx, dy);
                }
            }
        }
        for particle in &self.particles {
            commands.push(Command::Rect {
                x: particle.x.round() as i32,
                y: particle.y.round() as i32,
                w: if particle.life > 0.15 { 2 } else { 1 },
                h: if particle.life > 0.15 { 2 } else { 1 },
                color: particle.color,
            });
        }
    }

    pub fn snapshot(&self) -> JuiceSnapshot {
        JuiceSnapshot {
            shake: self.shake.clone(),
            hitstop: self.hitstop,
            tweens: self.tweens.clone(),
            particles: self.particles.clone(),
            squash: self.squash.clone(),
        }
    }

    pub fn restore(&mut self, snapshot: &JuiceSnapshot) {
        self.shake = snapshot.shake.clone();
        self.hitstop = snapshot.hitstop;
        self.tweens = snapshot.tweens.clone();
        self.particles = snapshot.particles.clone();
        self.squash = snapshot.squash.clone();
    }
}

fn shift(command: &mut Command, dx: i32, dy: i32) {
    match command {
        Command::Rect { x, y, .. }
        | Command::RectB { x, y, .. }
        | Command::Spr { x, y, .. }
        | Command::Text { x, y, .. }
        | Command::Cam { x, y } => {
            *x += dx;
            *y += dy;
        }
        Command::Clear { .. } => {}
    }
}

/// CÃƒÆ’Ã‚Â³pia dos props para diagnÃƒÆ’Ã‚Â³stico (`engine state --full`/MCP); nÃƒÆ’Ã‚Â£o simula.
pub fn squash_of(juice: &Juice, entity: u64) -> Option<(f32, f32)> {
    juice
        .squash
        .iter()
        .find(|s| s.entity == entity)
        .map(|s| (s.sx, s.sy))
}
