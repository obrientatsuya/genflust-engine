//! Sons opcionais do Live View (ENG-08-05-S03): chiptune sintetizado
//! determinístico, um timbre por categoria (role), com limite de vozes;
//! desligar o som nunca suprime o diagnóstico visual.
use crate::theme::Role;

pub const MAX_VOICES: usize = 4;
pub const SAMPLE_RATE: u32 = 22_050;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundCue {
    pub role: &'static str,
    pub timbre: &'static str,
    pub freq_hz: u32,
    pub duration_ms: u32,
    pub volume: u8,
}

impl SoundCue {
    pub fn for_role(role: Role) -> Self {
        match role {
            Role::Ok => Self {
                role: "ok",
                timbre: "square",
                freq_hz: 880,
                duration_ms: 60,
                volume: 70,
            },
            Role::Error => Self {
                role: "error",
                timbre: "saw",
                freq_hz: 220,
                duration_ms: 120,
                volume: 80,
            },
            Role::Change => Self {
                role: "change",
                timbre: "triangle",
                freq_hz: 440,
                duration_ms: 50,
                volume: 60,
            },
            Role::New => Self {
                role: "new",
                timbre: "square",
                freq_hz: 660,
                duration_ms: 70,
                volume: 65,
            },
        }
    }

    /// Síntese determinística (sem estado global) para teste/backend.
    pub fn synth(&self) -> Vec<f32> {
        let samples = (SAMPLE_RATE * self.duration_ms / 1000) as usize;
        let amp = f32::from(self.volume) / 100.0 * 0.4;
        (0..samples)
            .map(|i| {
                let t = i as f32 / SAMPLE_RATE as f32;
                let phase = (t * self.freq_hz as f32).fract();
                let wave = match self.timbre {
                    "saw" => 2.0 * phase - 1.0,
                    "triangle" => 1.0 - 4.0 * (phase - 0.5).abs(),
                    _ => {
                        if phase < 0.5 {
                            1.0
                        } else {
                            -1.0
                        }
                    }
                };
                let env = 1.0 - (i as f32 / samples.max(1) as f32);
                wave * env * amp
            })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveVoice {
    pub cue: SoundCue,
    pub remaining_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiveSound {
    pub enabled: bool,
    pub active: Vec<ActiveVoice>,
    pub played: Vec<SoundCue>,
    pub dropped: u64,
}

impl LiveSound {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ..Self::default()
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.active.clear();
        }
    }

    /// Dispara timbre da categoria se o som estiver ligado; limite de vozes.
    pub fn on_role(&mut self, role: Role) -> Option<SoundCue> {
        if !self.enabled {
            return None;
        }
        let cue = SoundCue::for_role(role);
        if self.active.len() >= MAX_VOICES {
            self.active.remove(0);
            self.dropped += 1;
        }
        self.active.push(ActiveVoice {
            cue: cue.clone(),
            remaining_ms: cue.duration_ms,
        });
        self.played.push(cue.clone());
        Some(cue)
    }

    pub fn tick_ms(&mut self, dt_ms: u32) {
        for voice in &mut self.active {
            voice.remaining_ms = voice.remaining_ms.saturating_sub(dt_ms);
        }
        self.active.retain(|voice| voice.remaining_ms > 0);
    }

    pub fn reset_played(&mut self) {
        self.played.clear();
        self.dropped = 0;
    }
}
