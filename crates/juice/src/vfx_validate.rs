//! Validação e dependências de VFX (ENG-08-01..03): mesma regra no editor,
//! no `check` e no runtime; erros E160 com faixa/correção.
use api::EngineError;

use crate::curve::SUPPORTED_EASINGS;
use crate::vfx_schema::{
    ALLOWED_TWEEN_PROPERTIES, Curves, EmitterSpec, Gradient, MAX_COUNT, MAX_EMITTERS,
    MAX_GRADIENT_COLORS, MAX_RATE, ScreenKind, ScreenSpec, TweenSpec, VFX_SCHEMA, VfxDoc,
};

/// Dependências externas de um efeito para o inspetor/check.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VfxDependencies {
    pub needs_audio: bool,
    pub textures: Vec<String>,
    pub sounds: Vec<String>,
    pub tween_property: Option<String>,
}
impl VfxDoc {
    /// Efeito padrão criado no editor (vazio -> explosão simples).
    pub fn template(name: &str) -> Self {
        Self {
            schema: VFX_SCHEMA,
            name: name.to_string(),
            emitters: vec![EmitterSpec::default()],
            screen: Some(ScreenSpec::default()),
            sounds: Vec::new(),
            tween: None,
            curves: Curves::default(),
            gradient: Gradient::default(),
            seed: 0,
        }
    }

    pub fn dependencies(&self) -> VfxDependencies {
        let mut deps = VfxDependencies {
            needs_audio: !self.sounds.is_empty(),
            ..VfxDependencies::default()
        };
        for emitter in &self.emitters {
            if let Some(texture) = &emitter.texture
                && !deps.textures.contains(texture)
            {
                deps.textures.push(texture.clone());
            }
        }
        for sound in &self.sounds {
            deps.sounds.push(sound.name.clone());
        }
        if let Some(tween) = &self.tween {
            deps.tween_property = Some(tween.property.clone());
        }
        deps
    }

    /// Validação única de faixas e referências internas (E160).
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.schema != VFX_SCHEMA {
            return Err(vfx_err(format!(
                "schema {} incompatible (current {VFX_SCHEMA})",
                self.schema
            )));
        }
        if !valid_name(&self.name) {
            return Err(vfx_err(format!("invalid effect name: {:?}", self.name)));
        }
        if self.emitters.is_empty()
            && self.screen.is_none()
            && self.sounds.is_empty()
            && self.tween.is_none()
        {
            return Err(vfx_err(
                "empty effect: add an emitter, screen, sound or tween",
            ));
        }
        if self.emitters.len() > MAX_EMITTERS {
            return Err(vfx_err(format!(
                "at most {MAX_EMITTERS} emitters per effect"
            )));
        }
        for (index, emitter) in self.emitters.iter().enumerate() {
            validate_emitter(emitter, index)?;
        }
        if let Some(screen) = &self.screen {
            validate_screen(screen)?;
        }
        for sound in &self.sounds {
            if !valid_name(&sound.name) {
                return Err(vfx_err(format!("invalid sound name: {:?}", sound.name)));
            }
            finite_range("sound.volume", sound.volume, 0.0, 1.0)?;
            finite_range("sound.delay", sound.delay, 0.0, 10.0)?;
        }
        if let Some(tween) = &self.tween {
            validate_tween(tween)?;
        }
        self.curves.size.validate("size", 0.1, 16.0)?;
        self.curves.alpha.validate("alpha", 0.0, 1.0)?;
        self.curves.speed.validate("speed", 0.0, 4.0)?;
        if self.gradient.colors.is_empty()
            || self.gradient.colors.len() > MAX_GRADIENT_COLORS
            || self.gradient.colors.iter().any(|&c| c >= 32)
        {
            return Err(vfx_err(
                "gradient.colors needs 1..=8 palette indices (0..31)",
            ));
        }
        Ok(())
    }
}

pub fn validate_emitter(emitter: &EmitterSpec, index: usize) -> Result<(), EngineError> {
    let p = |field: &str| format!("emitter[{index}].{field}");
    if !emitter.burst && !emitter.continuous {
        return Err(vfx_err(format!(
            "{}: enable burst and/or continuous",
            p("burst")
        )));
    }
    if emitter.burst && (emitter.count == 0 || emitter.count > MAX_COUNT) {
        return Err(vfx_err(format!(
            "{} must be in 1..={MAX_COUNT}",
            p("count")
        )));
    }
    if emitter.continuous {
        finite_range(&p("rate"), emitter.rate, 0.1, MAX_RATE)?;
        finite_range(&p("duration"), emitter.duration, 0.05, 10.0)?;
    }
    finite_range(&p("lifetime[0]"), emitter.lifetime[0], 0.02, 5.0)?;
    finite_range(&p("lifetime[1]"), emitter.lifetime[1], 0.02, 5.0)?;
    if emitter.lifetime[0] > emitter.lifetime[1] {
        return Err(vfx_err(format!("{}: min > max", p("lifetime"))));
    }
    finite_range(&p("speed[0]"), emitter.speed[0], 0.0, 500.0)?;
    finite_range(&p("speed[1]"), emitter.speed[1], 0.0, 500.0)?;
    if emitter.speed[0] > emitter.speed[1] {
        return Err(vfx_err(format!("{}: min > max", p("speed"))));
    }
    finite_range(&p("gravity"), emitter.gravity, -500.0, 500.0)?;
    finite_range(&p("direction"), emitter.direction, -360.0, 720.0)?;
    finite_range(&p("spread"), emitter.spread, 0.0, 360.0)?;
    for i in 0..2 {
        finite_range(&p("rotation"), emitter.rotation[i], -720.0, 720.0)?;
        finite_range(&p("spin"), emitter.spin[i], -720.0, 720.0)?;
    }
    finite_range(&p("radius"), emitter.radius, 0.0, 320.0)?;
    finite_range(&p("delay"), emitter.delay, 0.0, 10.0)?;
    if let Some(texture) = &emitter.texture
        && !valid_name(texture)
    {
        return Err(vfx_err(format!("{} invalid: {texture:?}", p("texture"))));
    }
    Ok(())
}

pub fn validate_screen(screen: &ScreenSpec) -> Result<(), EngineError> {
    let (min_amp, max_amp) = match screen.kind {
        ScreenKind::SlowMo => (0.1, 0.9),
        ScreenKind::Flash => (0.0, 1.0),
        ScreenKind::Shake | ScreenKind::Hitstop => (0.0, 64.0),
    };
    finite_range("screen.amplitude", screen.amplitude, min_amp, max_amp)?;
    finite_range("screen.duration", screen.duration, 0.01, 10.0)?;
    finite_range("screen.delay", screen.delay, 0.0, 10.0)?;
    if let Some(domain) = screen.domain
        && domain != screen.kind.domain()
    {
        return Err(vfx_err(format!(
            "screen.domain {} incompatible with {} ({} -> {})",
            domain.label(),
            screen.kind.label(),
            screen.kind.label(),
            screen.kind.domain().label()
        )));
    }
    if let Some(color) = screen.color
        && color >= 32
    {
        return Err(vfx_err("screen.color must be an index 0..31"));
    }
    if let Some(curve) = &screen.curve {
        curve.validate("screen", 0.0, 1.0)?;
    }
    Ok(())
}

pub fn validate_tween(tween: &TweenSpec) -> Result<(), EngineError> {
    if !ALLOWED_TWEEN_PROPERTIES.contains(&tween.property.as_str()) {
        return Err(vfx_err(format!(
            "invalid tween.property: {:?}; use {}",
            tween.property,
            ALLOWED_TWEEN_PROPERTIES.join("|")
        )));
    }
    if !tween.to.is_finite() {
        return Err(vfx_err("tween.to must be finite"));
    }
    finite_range("tween.duration", tween.duration, 0.01, 10.0)?;
    finite_range("tween.delay", tween.delay, 0.0, 10.0)?;
    if !SUPPORTED_EASINGS.contains(&tween.ease.as_str()) {
        return Err(vfx_err(format!(
            "invalid tween.ease: {:?}; use {}",
            tween.ease,
            SUPPORTED_EASINGS.join("|")
        )));
    }
    Ok(())
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

fn finite_range(field: &str, value: f32, min: f32, max: f32) -> Result<(), EngineError> {
    if !value.is_finite() || value < min || value > max {
        return Err(vfx_err(format!("{field}={value} outside {min}..={max}")));
    }
    Ok(())
}

pub fn vfx_err(msg: impl Into<String>) -> EngineError {
    EngineError::new(
        "E160",
        format!("Invalid VFX: {}", msg.into()),
        "fix the field/range in vfx/<name>.toml or in the editor and run engine check",
    )
}
