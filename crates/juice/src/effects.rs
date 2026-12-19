//! Visual trails and floating numbers (ENG-06-10): bounded, snapshot-safe
//! cosmetic effects appended to the command stream without touching gameplay.
use crate::{FloatingNumber, MAX_NUMBERS, MAX_TRAIL_POINTS, MAX_TRAILS, Trail};

impl crate::Juice {
    /// Adds/refreshes a short visual trail on an entity (no gameplay effect).
    pub fn trail(&mut self, entity: u64, color: u8, duration: f32) {
        let duration = duration.clamp(0.02, 5.0);
        if let Some(existing) = self.trails.iter_mut().find(|t| t.entity == entity) {
            existing.color = color.min(31);
            existing.remaining = duration;
            return;
        }
        if self.trails.len() >= MAX_TRAILS {
            self.trails.remove(0);
        }
        self.trails.push(Trail {
            entity,
            color: color.min(31),
            remaining: duration,
            points: Vec::with_capacity(MAX_TRAIL_POINTS),
        });
    }

    /// Adds a rising floating number/text (floating combat text).
    pub fn number(&mut self, x: f32, y: f32, text: &str, color: u8) {
        let mut clean: String = text
            .chars()
            .filter(|c| c.is_ascii_graphic() || *c == ' ')
            .take(16)
            .collect();
        if clean.trim().is_empty() {
            clean.push('?');
        }
        if self.numbers.len() >= MAX_NUMBERS {
            self.numbers.remove(0);
        }
        self.numbers.push(FloatingNumber {
            x,
            y,
            text: clean,
            color: color.min(31),
            remaining: 0.8,
            total: 0.8,
        });
    }
}
