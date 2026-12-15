//! Edições do documento VFX (ENG-08-01..03) usadas pela UI, testes e CLI:
//! todas passam por `VfxSession::edit` (validação + undo + preview reset).
use api::EngineError;
use juice::{EmitterSpec, GradientPolicy, Shape, VfxDoc, vfx_err};

use crate::vfx_session::VfxSession;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveProperty {
    Size,
    Alpha,
    Speed,
}

impl CurveProperty {
    pub fn label(self) -> &'static str {
        match self {
            CurveProperty::Size => "size",
            CurveProperty::Alpha => "alpha",
            CurveProperty::Speed => "speed",
        }
    }

    pub fn range(self) -> (f32, f32) {
        match self {
            CurveProperty::Size => (0.1, 16.0),
            CurveProperty::Alpha => (0.0, 1.0),
            CurveProperty::Speed => (0.0, 4.0),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompositionStep {
    pub order: usize,
    pub kind: &'static str,
    pub delay: f32,
    pub domain: &'static str,
    pub detail: String,
}

fn emitter_err(index: usize) -> EngineError {
    vfx_err(format!("emitter[{index}] não existe"))
}

impl VfxSession {
    pub fn set_seed(&mut self, seed: u64) -> Result<(), EngineError> {
        self.edit("seed", |doc| {
            doc.seed = seed;
            Ok(())
        })
    }

    pub fn add_emitter(&mut self) -> Result<usize, EngineError> {
        self.edit("adicionar emissor", |doc| {
            doc.emitters.push(EmitterSpec::default());
            Ok(doc.emitters.len() - 1)
        })
    }

    pub fn remove_emitter(&mut self, index: usize) -> Result<(), EngineError> {
        self.edit("remover emissor", |doc| {
            if index >= doc.emitters.len() {
                return Err(emitter_err(index));
            }
            doc.emitters.remove(index);
            Ok(())
        })
    }

    pub fn update_emitter(
        &mut self,
        index: usize,
        label: &str,
        f: impl FnOnce(&mut EmitterSpec),
    ) -> Result<(), EngineError> {
        self.edit(label, |doc| {
            let emitter = doc
                .emitters
                .get_mut(index)
                .ok_or_else(|| emitter_err(index))?;
            f(emitter);
            Ok(())
        })
    }

    pub fn set_emitter_count(&mut self, index: usize, count: u32) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.count", |e| e.count = count)
    }

    pub fn set_emitter_gravity(&mut self, index: usize, gravity: f32) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.gravity", |e| e.gravity = gravity)
    }

    pub fn set_emitter_lifetime(
        &mut self,
        index: usize,
        min: f32,
        max: f32,
    ) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.lifetime", |e| e.lifetime = [min, max])
    }

    pub fn set_emitter_speed(
        &mut self,
        index: usize,
        min: f32,
        max: f32,
    ) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.speed", |e| e.speed = [min, max])
    }

    pub fn set_emitter_shape(&mut self, index: usize, shape: Shape) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.shape", |e| e.shape = shape)
    }

    pub fn set_emitter_rotation(
        &mut self,
        index: usize,
        rotation: [f32; 2],
        spin: [f32; 2],
    ) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.rotation", |e| {
            e.rotation = rotation;
            e.spin = spin;
        })
    }

    pub fn set_emitter_emission(
        &mut self,
        index: usize,
        burst: bool,
        continuous: bool,
        rate: f32,
        duration: f32,
        loop_emission: bool,
    ) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.emission", |e| {
            e.burst = burst;
            e.continuous = continuous;
            e.rate = rate;
            e.duration = duration;
            e.loop_emission = loop_emission;
        })
    }

    pub fn set_emitter_delay(&mut self, index: usize, delay: f32) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.delay", |e| e.delay = delay)
    }

    pub fn set_emitter_texture(
        &mut self,
        index: usize,
        texture: Option<String>,
    ) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.texture", |e| e.texture = texture)
    }

    pub fn set_emitter_direction(
        &mut self,
        index: usize,
        direction: f32,
        spread: f32,
    ) -> Result<(), EngineError> {
        self.update_emitter(index, "emitter.direction", |e| {
            e.direction = direction;
            e.spread = spread;
        })
    }

    pub fn curve(&self, property: CurveProperty) -> &juice::Curve {
        match property {
            CurveProperty::Size => &self.doc.curves.size,
            CurveProperty::Alpha => &self.doc.curves.alpha,
            CurveProperty::Speed => &self.doc.curves.speed,
        }
    }

    fn curve_mut(doc: &mut VfxDoc, property: CurveProperty) -> &mut juice::Curve {
        match property {
            CurveProperty::Size => &mut doc.curves.size,
            CurveProperty::Alpha => &mut doc.curves.alpha,
            CurveProperty::Speed => &mut doc.curves.speed,
        }
    }

    /// Tempo duplicado: regra explícita substitui o valor da chave no mesmo t.
    pub fn set_curve_key(
        &mut self,
        property: CurveProperty,
        t: f32,
        value: f32,
        tangent_in: Option<f32>,
        tangent_out: Option<f32>,
    ) -> Result<bool, EngineError> {
        self.edit("keyframe", |doc| {
            Self::curve_mut(doc, property).set_key(t, value, tangent_in, tangent_out)
        })
    }

    pub fn move_curve_key(
        &mut self,
        property: CurveProperty,
        index: usize,
        t: f32,
        value: f32,
    ) -> Result<(), EngineError> {
        self.edit("mover keyframe", |doc| {
            Self::curve_mut(doc, property).move_key(index, t, value)
        })
    }

    pub fn remove_curve_key(
        &mut self,
        property: CurveProperty,
        index: usize,
    ) -> Result<(), EngineError> {
        self.edit("remover keyframe", |doc| {
            Self::curve_mut(doc, property).remove_key(index)
        })
    }

    /// Extremos amostrados da curva (preview mostra valores/clipping).
    pub fn curve_bounds(&self, property: CurveProperty, steps: usize) -> (f32, f32) {
        self.curve(property).sampled_bounds(steps)
    }

    pub fn set_gradient_colors(&mut self, colors: Vec<u8>) -> Result<(), EngineError> {
        self.edit("gradient", |doc| {
            doc.gradient.colors = colors;
            doc.gradient.policy = GradientPolicy::Step;
            Ok(())
        })
    }

    pub fn set_gradient_color(&mut self, index: usize, color: u8) -> Result<(), EngineError> {
        self.edit("cor do gradient", |doc| {
            let Some(slot) = doc.gradient.colors.get_mut(index) else {
                return Err(vfx_err(format!("gradient[{index}] não existe")));
            };
            *slot = color;
            Ok(())
        })
    }

    pub fn add_gradient_color(&mut self, color: u8) -> Result<(), EngineError> {
        self.edit("cor do gradient", |doc| {
            doc.gradient.colors.push(color);
            Ok(())
        })
    }

    pub fn remove_gradient_color(&mut self, index: usize) -> Result<(), EngineError> {
        self.edit("cor do gradient", |doc| {
            if index >= doc.gradient.colors.len() || doc.gradient.colors.len() <= 1 {
                return Err(vfx_err("gradient precisa de ao menos uma cor"));
            }
            doc.gradient.colors.remove(index);
            Ok(())
        })
    }
}
