//! Efeitos de tela, tween/easing, som e composição em sequência do VFX
//! (ENG-08-03): todas as edições validam antes de trocar preview/histórico.
use api::EngineError;
use juice::{
    ScreenKind, ScreenSpec, SoundSpec, TimeDomain, TweenSpec, validate_screen, validate_tween,
    vfx_err,
};

use crate::vfx_edit::CompositionStep;
use crate::vfx_session::VfxSession;

impl VfxSession {
    pub fn set_screen(&mut self, screen: Option<ScreenSpec>) -> Result<(), EngineError> {
        self.edit("screen", |doc| {
            if let Some(screen) = &screen {
                validate_screen(screen)?;
            }
            doc.screen = screen;
            Ok(())
        })
    }

    pub fn set_screen_kind(&mut self, kind: ScreenKind) -> Result<(), EngineError> {
        self.edit("screen.kind", |doc| {
            let screen = doc.screen.get_or_insert_with(ScreenSpec::default);
            screen.kind = kind;
            screen.domain = None;
            Ok(())
        })
    }

    pub fn set_screen_amplitude(&mut self, amplitude: f32) -> Result<(), EngineError> {
        self.edit("screen.amplitude", |doc| {
            let screen = doc.screen.as_mut().ok_or_else(|| vfx_err("no screen"))?;
            screen.amplitude = amplitude;
            Ok(())
        })
    }

    pub fn set_screen_duration(&mut self, duration: f32) -> Result<(), EngineError> {
        self.edit("screen.duration", |doc| {
            let screen = doc.screen.as_mut().ok_or_else(|| vfx_err("no screen"))?;
            screen.duration = duration;
            Ok(())
        })
    }

    pub fn set_screen_curve(&mut self, curve: Option<juice::Curve>) -> Result<(), EngineError> {
        self.edit("screen.curve", |doc| {
            let screen = doc.screen.as_mut().ok_or_else(|| vfx_err("no screen"))?;
            screen.curve = curve;
            Ok(())
        })
    }

    pub fn set_screen_delay(&mut self, delay: f32) -> Result<(), EngineError> {
        self.edit("screen.delay", |doc| {
            let screen = doc.screen.as_mut().ok_or_else(|| vfx_err("no screen"))?;
            screen.delay = delay;
            Ok(())
        })
    }

    pub fn set_tween(&mut self, tween: Option<TweenSpec>) -> Result<(), EngineError> {
        self.edit("tween", |doc| {
            if let Some(tween) = &tween {
                validate_tween(tween)?;
            }
            doc.tween = tween;
            Ok(())
        })
    }

    pub fn set_tween_property(&mut self, property: &str) -> Result<(), EngineError> {
        self.edit("tween.property", |doc| {
            let tween = doc.tween.as_mut().ok_or_else(|| vfx_err("no tween"))?;
            let mut candidate = tween.clone();
            candidate.property = property.to_string();
            validate_tween(&candidate)?;
            tween.property = property.to_string();
            Ok(())
        })
    }

    pub fn set_tween_ease(&mut self, ease: &str) -> Result<(), EngineError> {
        self.edit("tween.ease", |doc| {
            let tween = doc.tween.as_mut().ok_or_else(|| vfx_err("no tween"))?;
            let mut candidate = tween.clone();
            candidate.ease = ease.to_string();
            validate_tween(&candidate)?;
            tween.ease = ease.to_string();
            Ok(())
        })
    }

    pub fn set_tween_to(&mut self, to: f64) -> Result<(), EngineError> {
        self.edit("tween.to", |doc| {
            let tween = doc.tween.as_mut().ok_or_else(|| vfx_err("no tween"))?;
            tween.to = to;
            Ok(())
        })
    }

    pub fn add_sound(&mut self, sound: SoundSpec) -> Result<(), EngineError> {
        self.edit("sound", |doc| {
            doc.sounds.push(sound);
            Ok(())
        })
    }

    pub fn remove_sound(&mut self, index: usize) -> Result<(), EngineError> {
        self.edit("sound", |doc| {
            if index >= doc.sounds.len() {
                return Err(vfx_err(format!("sound[{index}] does not exist")));
            }
            doc.sounds.remove(index);
            Ok(())
        })
    }

    pub fn screen_domain(&self) -> Option<TimeDomain> {
        self.doc.screen.as_ref().map(|s| s.effective_domain())
    }

    /// Plano de composição em sequência (ordenado por delay; empate estável).
    pub fn composition_plan(&self) -> Vec<CompositionStep> {
        let mut steps: Vec<(f32, &'static str, &'static str, String)> = Vec::new();
        for (index, emitter) in self.doc.emitters.iter().enumerate() {
            let detail = if emitter.continuous {
                format!(
                    "#{index} continuous {:.1}/s for {:.2}s ({})",
                    emitter.rate,
                    emitter.duration,
                    emitter.shape.label()
                )
            } else {
                format!(
                    "#{index} burst {} ({})",
                    emitter.count,
                    emitter.shape.label()
                )
            };
            steps.push((emitter.delay, "emitter", "presentation", detail));
        }
        if let Some(screen) = &self.doc.screen {
            steps.push((
                screen.delay,
                "screen",
                screen.effective_domain().label(),
                format!(
                    "{} amp={:.2} dur={:.2}s",
                    screen.kind.label(),
                    screen.amplitude,
                    screen.duration
                ),
            ));
        }
        for sound in &self.doc.sounds {
            steps.push((
                sound.delay,
                "sound",
                "presentation",
                format!("{} vol={:.2}", sound.name, sound.volume),
            ));
        }
        if let Some(tween) = &self.doc.tween {
            steps.push((
                tween.delay,
                "tween",
                "simulation",
                format!(
                    "{} -> {} in {:.2}s ({})",
                    tween.property, tween.to, tween.duration, tween.ease
                ),
            ));
        }
        steps.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        steps
            .into_iter()
            .enumerate()
            .map(|(order, (delay, kind, domain, detail))| CompositionStep {
                order,
                kind,
                delay,
                domain,
                detail,
            })
            .collect()
    }
}
