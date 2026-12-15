//! Preview determinístico de VFX (ENG-08-01/02/03): roda o MESMO `Juice` do
//! runtime sobre um mundo descartável, garantindo frames idênticos para o
//! mesmo seed/efeito e preview em loop com disparo manual.
use std::collections::BTreeMap;

use ecs::World;

use crate::types::{Flash, Particle, Shake, SlowMo};
use crate::vfx_schema::VfxDoc;
use crate::{Juice, MAX_ACTIVE_VFX, MAX_PARTICLES};

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewFrame {
    pub tick: u64,
    pub particles: Vec<Particle>,
    pub shake: Option<Shake>,
    pub flash: Option<Flash>,
    pub hitstop: f32,
    pub slowmo: Option<SlowMo>,
    pub active: usize,
    pub dropped: u64,
    pub sounds: Vec<(String, f32)>,
    pub hash: u64,
}

pub struct VfxPreviewSim {
    doc: VfxDoc,
    origin: (f32, f32),
    juice: Juice,
    world: World,
    tick: u64,
    sounds: Vec<(String, f32)>,
    manual_loop: bool,
}

impl VfxPreviewSim {
    pub fn new(doc: VfxDoc, origin: (f32, f32)) -> Self {
        let mut juice = Juice::new();
        juice.set_audio_available(true);
        let mut effects = BTreeMap::new();
        effects.insert(doc.name.clone(), doc.clone());
        juice.set_effects(effects);
        Self {
            doc,
            origin,
            juice,
            world: World::new(),
            tick: 0,
            sounds: Vec::new(),
            manual_loop: false,
        }
    }

    /// Reinicia o preview com a mesma seed/efeito (primeiro frame idêntico).
    pub fn reset(&mut self) {
        let doc = self.doc.clone();
        let origin = self.origin;
        let loop_flag = self.manual_loop;
        *self = Self::new(doc, origin);
        self.manual_loop = loop_flag;
    }

    pub fn doc(&self) -> &VfxDoc {
        &self.doc
    }

    pub fn reload(&mut self, doc: VfxDoc) {
        self.doc = doc;
        self.reset();
    }

    pub fn set_loop(&mut self, enabled: bool) {
        self.manual_loop = enabled;
    }

    pub fn ticking_loop(&self) -> bool {
        self.manual_loop
    }

    /// Duração nominal do efeito em segundos (para loop/barra de tempo).
    pub fn duration_seconds(&self) -> f32 {
        effect_duration(&self.doc)
    }

    /// Disparo manual: mesmo seed/counter produz os mesmos frames.
    pub fn trigger(&mut self) -> Result<(), api::EngineError> {
        let name = self.doc.name.clone();
        let (x, y) = self.origin;
        let result = self.juice.fx(&name, x, y);
        self.collect_sounds();
        result
    }

    /// Avança `dt` segundos e devolve o frame observável.
    pub fn step(&mut self, dt: f32) -> PreviewFrame {
        let _ = self.juice.step_mode(dt, &mut self.world);
        self.collect_sounds();
        self.tick += 1;
        let frame = PreviewFrame {
            tick: self.tick,
            particles: self.juice.particles.clone(),
            shake: self.juice.shake.clone(),
            flash: self.juice.flash.clone(),
            hitstop: self.juice.hitstop,
            slowmo: self.juice.slowmo.clone(),
            active: self.juice.active.len(),
            dropped: self.juice.dropped_particles,
            sounds: self.sounds.clone(),
            hash: self.frame_hash(),
        };
        if self.manual_loop {
            let duration = self.duration_seconds();
            if duration > 0.0 && (self.tick as f32 * dt) >= duration {
                let doc = self.doc.clone();
                let origin = self.origin;
                *self = Self::new(doc, origin);
                self.manual_loop = true;
                let _ = self.trigger();
            }
        }
        frame
    }

    pub fn frame(&self) -> PreviewFrame {
        PreviewFrame {
            tick: self.tick,
            particles: self.juice.particles.clone(),
            shake: self.juice.shake.clone(),
            flash: self.juice.flash.clone(),
            hitstop: self.juice.hitstop,
            slowmo: self.juice.slowmo.clone(),
            active: self.juice.active.len(),
            dropped: self.juice.dropped_particles,
            sounds: self.sounds.clone(),
            hash: self.frame_hash(),
        }
    }

    pub fn cost(&self) -> Cost {
        Cost {
            active: self.juice.active.len(),
            capacity: MAX_ACTIVE_VFX,
            particles: self.juice.particles.len(),
            particle_capacity: MAX_PARTICLES,
            dropped: self.juice.dropped_particles,
        }
    }

    pub fn juice(&self) -> &Juice {
        &self.juice
    }

    fn collect_sounds(&mut self) {
        let new = self.juice.take_sounds();
        if !new.is_empty() {
            self.sounds.extend(new);
        }
    }

    fn frame_hash(&self) -> u64 {
        let mut bytes = Vec::with_capacity(16 + self.juice.particles.len() * 24);
        bytes.extend_from_slice(&self.tick.to_le_bytes());
        if let Some(shake) = &self.juice.shake {
            bytes.extend_from_slice(&shake.amp.to_bits().to_le_bytes());
            bytes.extend_from_slice(&shake.remaining.to_bits().to_le_bytes());
        }
        bytes.extend_from_slice(&self.juice.hitstop.to_bits().to_le_bytes());
        for p in &self.juice.particles {
            for value in [p.x, p.y, p.size, p.alpha, p.rotation] {
                bytes.extend_from_slice(&value.to_bits().to_le_bytes());
            }
            bytes.push(p.color);
        }
        crate::vfx_io::fnv1a(&bytes)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cost {
    pub active: usize,
    pub capacity: usize,
    pub particles: usize,
    pub particle_capacity: usize,
    pub dropped: u64,
}

impl Cost {
    pub fn saturated(&self) -> bool {
        self.active >= self.capacity || self.particles >= self.particle_capacity || self.dropped > 0
    }
}

pub fn effect_duration(doc: &VfxDoc) -> f32 {
    let mut end = 0.0f32;
    for emitter in &doc.emitters {
        let active_end = if emitter.burst {
            emitter.delay + emitter.lifetime[1]
        } else if emitter.continuous {
            emitter.delay + emitter.duration + emitter.lifetime[1]
        } else {
            emitter.delay
        };
        end = end.max(active_end);
    }
    if let Some(screen) = &doc.screen {
        end = end.max(screen.delay + screen.duration);
    }
    for sound in &doc.sounds {
        end = end.max(sound.delay);
    }
    if let Some(tween) = &doc.tween {
        end = end.max(tween.delay + tween.duration);
    }
    end.max(0.1)
}
