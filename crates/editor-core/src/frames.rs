//! Frames, durações e normalização de metadados da timeline (ENG-07-07).
use api::{EngineError, TRANSPARENT};

use crate::session::EditSession;

fn idx_err(msg: String, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

pub(crate) fn move_index(idx: usize, from: usize, to: usize) -> usize {
    if idx == from {
        to
    } else if from < to && idx > from && idx <= to {
        idx - 1
    } else if from > to && idx >= to && idx < from {
        idx + 1
    } else {
        idx
    }
}

impl EditSession {
    pub fn add_frame(&mut self) -> Result<usize, EngineError> {
        self.edit("add frame", |s| {
            let len = (s.width() as usize) * (s.height() as usize);
            let blank = vec![TRANSPARENT; len];
            let new_frame = vec![blank; s.layers.len()];
            s.frames.push(new_frame);
            if !s.doc.meta.frame_durations.is_empty() {
                s.doc.meta.frame_durations.push(1);
            }
            let index = s.frames.len() - 1;
            s.active_frame = index;
            normalise_timeline_meta(&mut s.doc.meta, s.frames.len());
            Ok(index)
        })
    }

    pub fn duplicate_frame(&mut self, index: usize) -> Result<usize, EngineError> {
        if index >= self.frames.len() {
            return Err(idx_err(
                format!("frame {index} does not exist"),
                "use an index in 0..frames-1",
            ));
        }
        self.edit("duplicate frame", move |s| {
            let copy = s.frames[index].clone();
            s.frames.insert(index + 1, copy);
            if !s.doc.meta.frame_durations.is_empty() {
                let duration = s.doc.meta.frame_durations.get(index).copied().unwrap_or(1);
                s.doc.meta.frame_durations.insert(index + 1, duration);
            }
            let frames = s.frames.len();
            for anim in &mut s.doc.meta.animations {
                if anim.from > index as u32 {
                    anim.from += 1;
                }
                if anim.to > index as u32 {
                    anim.to += 1;
                }
            }
            for tag in &mut s.doc.meta.timeline {
                if tag.from > index as u32 {
                    tag.from += 1;
                }
                if tag.to > index as u32 {
                    tag.to += 1;
                }
            }
            normalise_timeline_meta(&mut s.doc.meta, frames);
            s.active_frame = index + 1;
            Ok(index + 1)
        })
    }

    pub fn remove_frame(&mut self, index: usize) -> Result<(), EngineError> {
        if index >= self.frames.len() {
            return Err(idx_err(
                format!("frame {index} does not exist"),
                "use an index in 0..frames-1",
            ));
        }
        if self.frames.len() <= 1 {
            return Err(idx_err(
                "cannot remove the last frame".into(),
                "keep at least one frame in the document",
            ));
        }
        self.edit("remove frame", move |s| {
            s.frames.remove(index);
            if !s.doc.meta.frame_durations.is_empty() && index < s.doc.meta.frame_durations.len() {
                s.doc.meta.frame_durations.remove(index);
            }
            let frames = s.frames.len();
            let idx = index as u32;
            s.doc.meta.animations.retain_mut(|anim| {
                if anim.from > idx {
                    anim.from -= 1;
                }
                if anim.to >= idx {
                    anim.to = anim.to.saturating_sub(1);
                }
                anim.from < frames as u32 && anim.to >= anim.from && anim.to < frames as u32
            });
            s.doc.meta.timeline.retain_mut(|tag| {
                if tag.from > idx {
                    tag.from -= 1;
                }
                if tag.to >= idx {
                    tag.to = tag.to.saturating_sub(1);
                }
                tag.from < frames as u32 && tag.to >= tag.from && tag.to < frames as u32
            });
            normalise_timeline_meta(&mut s.doc.meta, frames);
            s.active_frame = if s.active_frame == index {
                index.min(frames - 1)
            } else if s.active_frame > index {
                s.active_frame - 1
            } else {
                s.active_frame
            };
            Ok(())
        })
    }

    pub fn move_frame(&mut self, from: usize, to: usize) -> Result<(), EngineError> {
        if from >= self.frames.len() || to >= self.frames.len() {
            return Err(idx_err(
                format!("frame outside 0..{}", self.frames.len().saturating_sub(1)),
                "use valid frame indices",
            ));
        }
        if from == to {
            return Ok(());
        }
        self.edit("reorder frames", move |s| {
            let frame = s.frames.remove(from);
            s.frames.insert(to, frame);
            if !s.doc.meta.frame_durations.is_empty() && from < s.doc.meta.frame_durations.len() {
                let duration = s.doc.meta.frame_durations.remove(from);
                let at = to.min(s.doc.meta.frame_durations.len());
                s.doc.meta.frame_durations.insert(at, duration);
            }
            let map = |i: u32| -> u32 { move_index(i as usize, from, to) as u32 };
            for anim in &mut s.doc.meta.animations {
                let a = map(anim.from);
                let b = map(anim.to);
                anim.from = a.min(b);
                anim.to = a.max(b);
            }
            for tag in &mut s.doc.meta.timeline {
                let a = map(tag.from);
                let b = map(tag.to);
                tag.from = a.min(b);
                tag.to = a.max(b);
            }
            let frames = s.frames.len();
            normalise_timeline_meta(&mut s.doc.meta, frames);
            s.active_frame = move_index(s.active_frame, from, to);
            Ok(())
        })
    }

    /// Effective hold duration for a frame (explicit ticks or fps fallback).
    pub fn frame_duration(&self, frame: usize) -> u32 {
        assets::frame_ticks(&self.doc.meta, self.doc.meta.fps.max(1), frame as u32)
    }

    pub fn set_frame_duration(&mut self, frame: usize, ticks: u32) -> Result<(), EngineError> {
        if frame >= self.frames.len() {
            return Err(idx_err(
                format!("frame {frame} does not exist"),
                "use an index in 0..frames-1",
            ));
        }
        if ticks == 0 {
            return Err(idx_err(
                "frame duration must be > 0 ticks".into(),
                "use integer ticks at 60Hz (e.g. 8 = ~7.5 fps)",
            ));
        }
        self.edit("frame duration", move |s| {
            if s.doc.meta.frame_durations.is_empty() {
                let fps = s.doc.meta.fps.max(1);
                let meta = s.doc.meta.clone();
                s.doc.meta.frame_durations = (0..s.frames.len() as u32)
                    .map(|f| assets::frame_ticks(&meta, fps, f))
                    .collect();
            }
            s.doc.meta.frame_durations[frame] = ticks;
            Ok(())
        })
    }
}

/// Remove/clampa animações e tags que ficariam com referência pendente.
pub(crate) fn normalise_timeline_meta(meta: &mut assets::AssetMeta, frames: usize) {
    let max = frames.saturating_sub(1) as u32;
    meta.frames = frames.max(1) as u32;
    meta.animations.retain_mut(|anim| {
        if anim.from > max {
            return false;
        }
        anim.to = anim.to.min(max);
        anim.to >= anim.from && anim.fps > 0 && !anim.name.is_empty()
    });
    meta.timeline.retain_mut(|tag| {
        if tag.from > max {
            return false;
        }
        tag.to = tag.to.min(max);
        tag.to >= tag.from && !tag.name.is_empty()
    });
    if meta.frame_durations.len() != frames.max(1) {
        if meta.frame_durations.is_empty() {
            return;
        }
        meta.frame_durations.resize(frames.max(1), 1);
        for d in &mut meta.frame_durations {
            *d = (*d).max(1);
        }
    }
}
