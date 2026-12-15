//! Palette index remapping: distinct from color edits; reduction needs an
//! explicit policy for used indices without a mapping (E158).
use api::{EngineError, TRANSPARENT};

use crate::palette_ops::ChangeScope;
use crate::session::EditSession;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemapPolicy {
    /// Fail (E158) when a used index has no mapping.
    Fail,
    /// Explicit policy: unmapped indices become transparency.
    DropMissingToTransparent,
}

fn pal_err(msg: impl Into<String>, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

impl EditSession {
    /// Remap one pixel index to another (does not change definitions).
    pub fn remap_color(&mut self, from: u8, to: u8) -> Result<ChangeScope, EngineError> {
        let len = self.doc.palette.len();
        if from as usize >= len || (to as usize >= len && to != TRANSPARENT) {
            return Err(pal_err(
                format!("invalid remap: {from} -> {to}"),
                "use indices inside the current palette (or transparent as destination)",
            ));
        }
        let mut pixels_changed = 0usize;
        let mut layers = std::collections::BTreeSet::new();
        let mut frames = std::collections::BTreeSet::new();
        for (fi, frame) in self.frames.iter().enumerate() {
            for (li, layer) in frame.iter().enumerate() {
                let count = layer.iter().filter(|&&p| p == from).count();
                if count > 0 {
                    pixels_changed += count;
                    frames.insert(fi);
                    layers.insert(li);
                }
            }
        }
        self.edit("remap index", move |s| {
            for frame in &mut s.frames {
                for layer in frame {
                    for p in layer.iter_mut() {
                        if *p == from {
                            *p = to;
                        }
                    }
                }
            }
            Ok(())
        })?;
        let scope = ChangeScope {
            kind: "pixel_remap",
            colors_changed: 0,
            pixels_changed,
            frames_affected: frames.len(),
            layers_affected: layers.len(),
            dropped: Vec::new(),
        };
        self.last_scope = Some(scope.clone());
        Ok(scope)
    }

    /// Remap using `map[old]`; used indices without mapping are diagnosed.
    pub fn remap_indices(&mut self, map: [Option<u8>; 32]) -> Result<ChangeScope, EngineError> {
        self.remap_indices_with_policy(map, RemapPolicy::Fail)
    }

    pub fn remap_indices_with_policy(
        &mut self,
        map: [Option<u8>; 32],
        policy: RemapPolicy,
    ) -> Result<ChangeScope, EngineError> {
        let palette_len = self.doc.palette.len();
        for (old, slot) in map.iter().enumerate() {
            if let Some(&new) = slot.as_ref()
                && (new as usize) >= palette_len
            {
                return Err(pal_err(
                    format!("remap table points index {old} to {new} outside palette"),
                    "destinations must be valid palette indices",
                ));
            }
        }
        let mut used = vec![0usize; palette_len];
        for frame in &self.frames {
            for layer in frame {
                for &p in layer {
                    if p != TRANSPARENT && (p as usize) < palette_len {
                        used[p as usize] += 1;
                    }
                }
            }
        }
        let mapped = |old: usize| -> Option<u8> { if old < 32 { map[old] } else { None } };
        let missing: Vec<(u8, usize)> = (0..palette_len)
            .filter(|&i| used[i] > 0 && mapped(i).is_none())
            .map(|i| (i as u8, used[i]))
            .collect();
        if !missing.is_empty() && policy == RemapPolicy::Fail {
            let list = missing
                .iter()
                .map(|(i, n)| format!("{i} ({n} px)"))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(EngineError::new(
                "E158",
                format!("reduced palette leaves unmapped indices: {list}"),
                "map the used indices or apply RemapPolicy::DropMissingToTransparent explicitly",
            ));
        }
        let mut pixels_changed = 0usize;
        let mut frames_set = std::collections::BTreeSet::new();
        let mut layers_set = std::collections::BTreeSet::new();
        for (fi, frame) in self.frames.iter().enumerate() {
            for (li, layer) in frame.iter().enumerate() {
                for &p in layer {
                    if p == TRANSPARENT || (p as usize) >= palette_len {
                        continue;
                    }
                    if mapped(p as usize) != Some(p) {
                        pixels_changed += 1;
                        frames_set.insert(fi);
                        layers_set.insert(li);
                    }
                }
            }
        }
        let dropped = if policy == RemapPolicy::DropMissingToTransparent {
            missing
        } else {
            Vec::new()
        };
        self.edit("remap palette", move |s| {
            let len = s.doc.palette.len();
            for frame in &mut s.frames {
                for layer in frame {
                    for p in layer.iter_mut() {
                        if *p == TRANSPARENT || (*p as usize) >= len {
                            continue;
                        }
                        let old = *p as usize;
                        *p = match if old < 32 { map[old] } else { None } {
                            Some(new) => new,
                            None => TRANSPARENT,
                        };
                    }
                }
            }
            Ok(())
        })?;
        let scope = ChangeScope {
            kind: "palette_remap",
            colors_changed: 0,
            pixels_changed,
            frames_affected: frames_set.len(),
            layers_affected: layers_set.len(),
            dropped,
        };
        self.last_scope = Some(scope.clone());
        Ok(scope)
    }
}
