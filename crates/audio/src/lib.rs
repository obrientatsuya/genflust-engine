//! Áudio opcional (ENGINE_VISION2 §9 fase 6): mixer em memória atrás de
//! `AudioSink`. O backend de dispositivo é opcional e fica fora do runtime
//! mínimo; `snd.play` só existe quando o projeto declara `features = ["audio"]`.
//!
//! Voicing (ENG-06-08): fixed channels `sfx|music|voice`, bounded voices per
//! channel and a preallocated slot pool so playback never allocates after
//! `Mixer::new` (names are capped at `MAX_NAME` bytes).
use api::{AudioSink, EngineError};

pub const MAX_EVENTS: usize = 64;
pub const MAX_NAME: usize = 64;
pub const MAX_CHANNEL_VOICES: usize = 16;
pub const CHANNELS: [&str; 3] = ["sfx", "music", "voice"];

#[derive(Debug, Clone, PartialEq)]
pub struct Played {
    pub name: String,
    pub volume: f32,
    channel: u8,
}

impl Played {
    pub fn channel(&self) -> &'static str {
        CHANNELS
            .get(self.channel as usize)
            .copied()
            .unwrap_or("sfx")
    }
}

#[derive(Debug)]
pub struct Mixer {
    played: Vec<Played>,
    free: Vec<Played>,
    counts: [usize; 3],
    overruns: [u64; 3],
    stopped: u32,
    muted: bool,
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

impl Mixer {
    pub fn new() -> Self {
        let mut free = Vec::with_capacity(MAX_EVENTS);
        for _ in 0..MAX_EVENTS {
            free.push(Played {
                name: String::with_capacity(MAX_NAME),
                volume: 0.0,
                channel: 0,
            });
        }
        Self {
            played: Vec::with_capacity(MAX_EVENTS),
            free,
            counts: [0; 3],
            overruns: [0; 3],
            stopped: 0,
            muted: false,
        }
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

    /// Playback pool capacities (stable after construction: no allocation in play).
    pub fn pool_capacity(&self) -> (usize, usize) {
        (self.played.capacity(), self.free.capacity())
    }

    pub fn channel_overruns(&self, channel: &str) -> u64 {
        channel_index(channel)
            .map(|i| self.overruns[i])
            .unwrap_or(0)
    }

    /// Structured diagnostics for saturated channels (E146).
    pub fn saturation_errors(&self) -> Vec<EngineError> {
        self.overruns
            .iter()
            .enumerate()
            .filter(|(_, n)| **n > 0)
            .map(|(i, n)| {
                EngineError::new(
                    "E146",
                    format!(
                        "canal de áudio '{}' saturou (limite {MAX_CHANNEL_VOICES} vozes, {n} descartes)",
                        CHANNELS[i]
                    ),
                    "reduza a taxa de snd.play no mesmo canal ou limpe vozes com stop_all",
                )
            })
            .collect()
    }

    pub fn clear(&mut self) {
        self.recycle_played();
    }

    fn recycle_played(&mut self) {
        for mut slot in self.played.drain(..) {
            slot.name.clear();
            self.free.push(slot);
        }
        self.counts = [0; 3];
    }

    /// Plays on an explicit channel (`sfx`, `music`, `voice`).
    pub fn play_in(&mut self, channel: &str, name: &str, volume: f32) -> Result<(), EngineError> {
        let ch = channel_index(channel).ok_or_else(|| {
            EngineError::new(
                "E146",
                format!("canal de áudio desconhecido: {channel}"),
                "use channel = sfx|music|voice (ou omita para sfx)",
            )
        })?;
        if name.trim().is_empty() {
            return Err(EngineError::new(
                "E146",
                "snd.play exige um nome de som",
                "use snd.play(\"hit\", 0.8)",
            ));
        }
        if name.len() > MAX_NAME {
            return Err(EngineError::new(
                "E146",
                format!(
                    "nome de som longo demais ({} bytes, máximo {MAX_NAME})",
                    name.len()
                ),
                "use nomes curtos de asset/som (até 64 bytes)",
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
        // Saturate per channel by recycling its oldest voice in place.
        if self.counts[ch] >= MAX_CHANNEL_VOICES
            && let Some(slot) = self.played.iter_mut().find(|p| p.channel as usize == ch)
        {
            slot.name.clear();
            slot.name.push_str(name);
            slot.volume = volume;
            self.overruns[ch] += 1;
            return Ok(());
        }
        let mut slot = self.take_slot(ch);
        slot.name.clear();
        slot.name.push_str(name);
        slot.volume = volume;
        slot.channel = ch as u8;
        self.played.push(slot);
        self.counts[ch] += 1;
        Ok(())
    }

    fn take_slot(&mut self, channel: usize) -> Played {
        if let Some(slot) = self.free.pop() {
            return slot;
        }
        // Global pool full: recycle oldest event, preserving buffers.
        let slot = self.played.remove(0);
        self.counts[slot.channel as usize] = self.counts[slot.channel as usize].saturating_sub(1);
        self.overruns[channel] += 1;
        slot
    }
}

fn channel_index(name: &str) -> Option<usize> {
    CHANNELS.iter().position(|c| *c == name)
}

impl AudioSink for Mixer {
    fn play(&mut self, name: &str, volume: f32) -> Result<(), EngineError> {
        self.play_in("sfx", name, volume)
    }

    fn stop_all(&mut self) {
        self.stopped += 1;
        self.recycle_played();
    }
}
