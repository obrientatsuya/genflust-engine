//! Runtime de efeitos VFX TOML sobre `Juice` (ENG-08-01/03): bursts,
//! contínuos, tela, sons e slow-mo determinísticos, com a mesma matemática do
//! preview (`vfx_particle`/`vfx_preview`).
use api::EngineError;
use ecs::World;

use crate::types::ActiveSound;
use crate::vfx_particle::{advance_particle, spawn_doc_particle, spawn_emission};
use crate::vfx_schema::{ScreenSpec, VfxDoc};
use crate::{ActiveEmitter, Juice, MAX_ACTIVE_VFX, MAX_PARTICLES};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct JuiceStep {
    pub hitstop: bool,
    pub slowmo_skip: bool,
}

impl Juice {
    pub(crate) fn trigger_effect(
        &mut self,
        effect: &VfxDoc,
        x: f32,
        y: f32,
    ) -> Result<(), EngineError> {
        effect.validate()?;
        if !effect.sounds.is_empty() && !self.audio_available {
            return Err(EngineError::new(
                "E161",
                format!(
                    "effect '{}' declares [[sound]] but audio support is unavailable",
                    effect.name
                ),
                "add features = [\"audio\"] to engine.toml or remove [[sound]] from the effect",
            ));
        }
        if self.active.len() >= MAX_ACTIVE_VFX {
            self.active.remove(0);
        }
        let seed = effect
            .seed
            .wrapping_add(self.trigger_counter.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        self.trigger_counter = self.trigger_counter.wrapping_add(1);
        let emitter_count = effect.emitters.len().max(1);
        for emitter_index in 0..emitter_count {
            let mut item = ActiveEmitter {
                effect: effect.name.clone(),
                emitter_index,
                origin: [x, y],
                seed,
                elapsed: 0.0,
                accumulator: 0.0,
                emitted: 0,
                burst_done: false,
                screen_done: emitter_index != 0 || effect.screen.is_none(),
                sound_done: true,
            };
            if let Some(emitter) = effect.emitters.get(emitter_index)
                && emitter.burst
                && emitter.delay <= 0.0
            {
                for mut particle in spawn_emission(effect, emitter_index, (x, y), seed, 0) {
                    advance_particle(&mut particle, 0.0);
                    self.push_particle(particle);
                }
                item.emitted = 1;
                item.burst_done = true;
            }
            if emitter_index == 0
                && let Some(screen) = &effect.screen
                && screen.delay <= 0.0
            {
                self.apply_screen(screen);
                item.screen_done = true;
            }
            self.active.push(item);
        }
        for sound in &effect.sounds {
            if sound.delay <= 0.0 {
                self.sound_queue.push((sound.name.clone(), sound.volume));
            } else {
                self.pending_sounds.push(ActiveSound {
                    name: sound.name.clone(),
                    volume: sound.volume,
                    remaining: sound.delay,
                });
            }
        }
        Ok(())
    }

    pub(crate) fn apply_screen(&mut self, screen: &ScreenSpec) {
        match screen.kind {
            crate::ScreenKind::Shake => {
                self.shake(screen.amplitude, screen.duration);
                if let Some(shake) = self.shake.as_mut() {
                    shake.curve = screen.curve.clone();
                }
            }
            crate::ScreenKind::Flash => {
                self.flash(
                    screen.color.unwrap_or(7),
                    screen.amplitude.clamp(0.0, 1.0),
                    screen.duration,
                    screen.curve.clone(),
                );
            }
            crate::ScreenKind::Hitstop => self.hitstop(screen.duration),
            crate::ScreenKind::SlowMo => self.slowmo(screen.amplitude, screen.duration),
        }
    }
}

pub(crate) fn step_mode(juice: &mut Juice, dt: f32, world: &mut World) -> JuiceStep {
    let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
    if juice.hitstop > 0.0 {
        juice.hitstop = (juice.hitstop - dt).max(0.0);
    }
    if let Some(shake) = juice.shake.as_mut() {
        shake.remaining = (shake.remaining - dt).max(0.0);
    }
    if juice.shake.as_ref().is_some_and(|s| s.remaining <= 0.0) {
        juice.shake = None;
    }
    if let Some(flash) = juice.flash.as_mut() {
        flash.remaining = (flash.remaining - dt).max(0.0);
    }
    if juice.flash.as_ref().is_some_and(|f| f.remaining <= 0.0) {
        juice.flash = None;
    }
    let mut slowmo_skip = false;
    if let Some(slow) = juice.slowmo.as_mut() {
        if slow.remaining > 0.0 {
            slow.accum += (1.0 - slow.factor).clamp(0.0, 1.0);
            if slow.accum >= 1.0 {
                slow.accum -= 1.0;
            } else {
                slowmo_skip = true;
            }
            slow.remaining = (slow.remaining - dt).max(0.0);
            if slow.remaining <= 0.0 {
                juice.slowmo = None;
                slowmo_skip = false;
            }
        } else {
            juice.slowmo = None;
        }
    }
    juice.apply_tweens(dt, world);

    let active = std::mem::take(&mut juice.active);
    let mut retained = Vec::with_capacity(active.len());
    for mut item in active {
        item.elapsed += dt;
        let effect = juice.effects.get(&item.effect).cloned();
        let mut done = effect.is_none();
        if let Some(effect) = effect {
            let emitter = effect.emitters.get(item.emitter_index).cloned();
            if let Some(emitter) = &emitter
                && item.elapsed >= emitter.delay
            {
                if emitter.burst && !item.burst_done {
                    for mut particle in spawn_emission(
                        &effect,
                        item.emitter_index,
                        (item.origin[0], item.origin[1]),
                        item.seed,
                        item.emitted,
                    ) {
                        advance_particle(&mut particle, 0.0);
                        juice.push_particle(particle);
                    }
                    item.emitted += 1;
                    item.burst_done = true;
                }
                if emitter.continuous {
                    let window = item.elapsed - emitter.delay;
                    if window <= emitter.duration || emitter.loop_emission {
                        item.accumulator += emitter.rate * dt;
                        let mut guard = 0;
                        while item.accumulator >= 1.0 && guard < 64 {
                            let mut particle = spawn_doc_particle(
                                &effect,
                                emitter,
                                (item.origin[0], item.origin[1]),
                                item.seed,
                                item.emitter_index,
                                item.emitted,
                                0,
                            );
                            advance_particle(&mut particle, 0.0);
                            juice.push_particle(particle);
                            item.emitted += 1;
                            item.accumulator -= 1.0;
                            guard += 1;
                        }
                        if guard == 64 {
                            item.accumulator = item.accumulator.min(1.0);
                        }
                    }
                }
            }
            if item.emitter_index == 0
                && !item.screen_done
                && let Some(screen) = &effect.screen
                && item.elapsed >= screen.delay
            {
                juice.apply_screen(screen);
                item.screen_done = true;
            }
            let emitter_done = match &emitter {
                None => true,
                Some(emitter) => {
                    let burst_done = !emitter.burst || item.burst_done;
                    let continuous_done = !emitter.continuous
                        || (!emitter.loop_emission
                            && item.elapsed >= emitter.delay + emitter.duration);
                    burst_done && continuous_done
                }
            };
            let screen_done = item.emitter_index != 0
                || item.screen_done
                || effect.screen.is_none()
                || effect
                    .screen
                    .as_ref()
                    .is_some_and(|s| item.elapsed >= s.delay && item.screen_done);
            done = emitter_done && screen_done;
        }
        if !done {
            retained.push(item);
        }
    }
    juice.active = retained;

    if !juice.pending_sounds.is_empty() {
        let sounds = std::mem::take(&mut juice.pending_sounds);
        for mut sound in sounds {
            sound.remaining -= dt;
            if sound.remaining <= 0.0 {
                juice.sound_queue.push((sound.name, sound.volume));
            } else {
                juice.pending_sounds.push(sound);
            }
        }
    }

    for particle in &mut juice.particles {
        advance_particle(particle, dt);
    }
    juice.particles.retain(|p| p.life > 0.0);
    if juice.particles.len() > MAX_PARTICLES {
        let extra = juice.particles.len() - MAX_PARTICLES;
        juice.particles.drain(0..extra);
        juice.dropped_particles = juice.dropped_particles.saturating_add(extra as u64);
    }
    for squash in &mut juice.squash {
        squash.remaining = (squash.remaining - dt).max(0.0);
    }
    juice.squash.retain(|s| s.remaining > 0.0);

    for trail in &mut juice.trails {
        trail.remaining = (trail.remaining - dt).max(0.0);
        if let Ok(transform) = world.transform(ecs::EntityId::from_raw(trail.entity)) {
            if trail.points.len() >= crate::MAX_TRAIL_POINTS {
                trail.points.remove(0);
            }
            trail.points.push(crate::TrailPoint {
                x: transform.x.to_f32(),
                y: transform.y.to_f32(),
                remaining: trail.remaining.max(0.05),
            });
        }
        for point in &mut trail.points {
            point.remaining = (point.remaining - dt).max(0.0);
        }
        trail.points.retain(|p| p.remaining > 0.0);
    }
    juice
        .trails
        .retain(|t| t.remaining > 0.0 && !t.points.is_empty());
    for number in &mut juice.numbers {
        number.remaining = (number.remaining - dt).max(0.0);
    }
    juice.numbers.retain(|n| n.remaining > 0.0);

    JuiceStep {
        hitstop: juice.hitstop_active(),
        slowmo_skip,
    }
}
