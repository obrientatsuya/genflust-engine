//! Áudio opcional (ENGINE_VISION2 §9 fase 6): mixer em memória atrás de
//! `AudioSink`. O backend de dispositivo é opcional e fica fora do runtime
//! mínimo; `snd.play` só existe quando o projeto declara `features = ["audio"]`.

use api::{AudioSink, EngineError};

pub const MAX_EVENTS: usize = 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct Played {
    pub name: String,
    pub volume: f32,
}

#[derive(Debug, Default)]
pub struct Mixer {
    played: Vec<Played>,
    stopped: u32,
    muted: bool,
}

impl Mixer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn played(&self) -> &[Played] {
        &self.played
    }

    pub fn stopped(&self) -> u32 {
        self.stopped
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub fn is_muted(&self) -> bool {
        self.muted
    }

    pub fn clear(&mut self) {
        self.played.clear();
    }
}

impl AudioSink for Mixer {
    fn play(&mut self, name: &str, volume: f32) -> Result<(), EngineError> {
        if name.trim().is_empty() {
            return Err(EngineError::new(
                "E146",
                "snd.play exige um nome de som",
                "use snd.play(\"hit\", 0.8)",
            ));
        }
        if !volume.is_finite() || !(0.0..=1.0).contains(&volume) {
            return Err(EngineError::new(
                "E146",
                format!("volume inválido: {volume}"),
                "use volume entre 0.0 e 1.0",
            ));
        }
        if self.muted || volume == 0.0 {
            return Ok(());
        }
        if self.played.len() == MAX_EVENTS {
            self.played.remove(0);
        }
        self.played.push(Played {
            name: name.to_string(),
            volume,
        });
        Ok(())
    }

    fn stop_all(&mut self) {
        self.stopped += 1;
        self.played.clear();
    }
}
