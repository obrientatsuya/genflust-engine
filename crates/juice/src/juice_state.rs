//! Render/estado serializável do `Juice` (ENG-08): decoração de comandos,
//! snapshot/restore e atualização de tweens; separado para manter R1.

use api::Command;
use ecs::{PropValue, World};

use crate::{Juice, JuiceSnapshot, ease_value};
impl Juice {
    pub fn decorate(&self, commands: &mut Vec<Command>, frame: u64) {
        if let Some(shake) = &self.shake {
            let ratio = (shake.remaining / shake.total.max(f32::EPSILON)).clamp(0.0, 1.0);
            let shaped = shake
                .curve
                .as_ref()
                .map(|c| c.sample_clamped(1.0 - ratio, 0.0, 1.0))
                .unwrap_or(ratio);
            let amp = (shake.amp * shaped).round() as i32;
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
        if let Some(flash) = &self.flash {
            let ratio = (flash.remaining / flash.total.max(f32::EPSILON)).clamp(0.0, 1.0);
            let amp = flash
                .curve
                .as_ref()
                .map(|c| c.sample_clamped(1.0 - ratio, 0.0, 1.0))
                .unwrap_or(ratio * flash.amplitude);
            if amp > 0.05 {
                commands.push(Command::Rect {
                    x: 0,
                    y: 0,
                    w: 320,
                    h: 180,
                    color: flash.color,
                });
            }
        }
        for particle in &self.particles {
            if particle.alpha <= 0.05 {
                continue;
            }
            let side = particle.size.round().max(1.0) as i32;
            commands.push(Command::Rect {
                x: particle.x.round() as i32 - side / 2,
                y: particle.y.round() as i32 - side / 2,
                w: side,
                h: side,
                color: particle.color,
            });
        }
        for trail in &self.trails {
            for point in &trail.points {
                if point.remaining <= 0.0 {
                    continue;
                }
                commands.push(Command::Rect {
                    x: point.x.round() as i32 - 1,
                    y: point.y.round() as i32 - 1,
                    w: 3,
                    h: 3,
                    color: trail.color,
                });
            }
        }
        for number in &self.numbers {
            if number.remaining <= 0.0 {
                continue;
            }
            let rise = ((1.0 - number.remaining / number.total.max(0.001)) * 10.0).round() as i32;
            commands.push(Command::Text {
                s: number.text.clone(),
                x: number.x.round() as i32,
                y: number.y.round() as i32 - rise,
                color: number.color,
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
            flash: self.flash.clone(),
            slowmo: self.slowmo.clone(),
            active: self.active.clone(),
            pending_sounds: self.pending_sounds.clone(),
            dropped_particles: self.dropped_particles,
            trails: self.trails.clone(),
            numbers: self.numbers.clone(),
        }
    }

    pub fn restore(&mut self, snapshot: &JuiceSnapshot) {
        self.shake = snapshot.shake.clone();
        self.hitstop = snapshot.hitstop;
        self.tweens = snapshot.tweens.clone();
        self.particles = snapshot.particles.clone();
        self.squash = snapshot.squash.clone();
        self.flash = snapshot.flash.clone();
        self.slowmo = snapshot.slowmo.clone();
        self.active = snapshot.active.clone();
        self.pending_sounds = snapshot.pending_sounds.clone();
        self.dropped_particles = snapshot.dropped_particles;
        self.trails = snapshot.trails.clone();
        self.numbers = snapshot.numbers.clone();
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

/// Cópia dos props para diagnóstico (`engine state --full`/MCP); não simula.
pub fn squash_of(juice: &Juice, entity: u64) -> Option<(f32, f32)> {
    juice
        .squash
        .iter()
        .find(|s| s.entity == entity)
        .map(|s| (s.sx, s.sy))
}

impl Juice {
    pub(crate) fn apply_tweens(&mut self, dt: f32, world: &mut World) {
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
            let value = from + (tween.to - from) * f64::from(ease_value(&tween.ease, t));
            world.set_prop(
                ecs::EntityId::from_raw(tween.entity),
                &tween.key,
                PropValue::Float(value),
            );
        }
        self.tweens.retain(|t| t.elapsed < t.duration);
    }
}
