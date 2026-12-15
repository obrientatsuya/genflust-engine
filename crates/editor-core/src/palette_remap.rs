//! Remapeamento de índices da paleta (ENG-07-08-S03/S04): distinto de
//! mudar a definição de uma cor; redução exige política explícita.
use api::{EngineError, TRANSPARENT};

use crate::palette_ops::ChangeScope;
use crate::session::EditSession;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemapPolicy {
    /// Falha (E158) se algum índice usado ficar sem correspondência.
    Fail,
    /// Política explícita: índices sem correspondência viram transparência.
    DropMissingToTransparent,
}

fn pal_err(msg: impl Into<String>, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

impl EditSession {
    /// Remapeia um índice de pixel para outro (não altera definições de cor).
    pub fn remap_color(&mut self, from: u8, to: u8) -> Result<ChangeScope, EngineError> {
        if from >= 32 || (to >= 32 && to != TRANSPARENT) {
            return Err(pal_err(
                format!("remapeamento inválido: {from} -> {to}"),
                "use índices 0..31 (ou transparente como destino)",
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
        self.edit("remapear índice", move |s| {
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

    /// Usa `map[old]` para remapear todos os índices; índices usados sem
    /// correspondência são diagnosticados (não há perda silenciosa).
    pub fn remap_indices(&mut self, map: [Option<u8>; 32]) -> Result<ChangeScope, EngineError> {
        self.remap_indices_with_policy(map, RemapPolicy::Fail)
    }

    pub fn remap_indices_with_policy(
        &mut self,
        map: [Option<u8>; 32],
        policy: RemapPolicy,
    ) -> Result<ChangeScope, EngineError> {
        for (old, slot) in map.iter().enumerate() {
            if let Some(&new) = slot.as_ref()
                && new >= 32
            {
                return Err(pal_err(
                    format!("mapa de remapeamento aponta índice {old} para {new} fora da paleta"),
                    "destinos devem ser 0..31",
                ));
            }
        }
        let mut used = [0usize; 32];
        for frame in &self.frames {
            for layer in frame {
                for &p in layer {
                    if p < 32 {
                        used[p as usize] += 1;
                    }
                }
            }
        }
        let missing: Vec<(u8, usize)> = (0..32u8)
            .filter(|&i| used[i as usize] > 0 && map[i as usize].is_none())
            .map(|i| (i, used[i as usize]))
            .collect();
        if !missing.is_empty() && policy == RemapPolicy::Fail {
            let list = missing
                .iter()
                .map(|(i, n)| format!("{i} ({n} px)"))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(EngineError::new(
                "E158",
                format!("paleta reduzida deixa índices sem correspondência: {list}"),
                "mapeie os índices usados ou aplique RemapPolicy::DropMissingToTransparent explicitamente",
            ));
        }
        let mut pixels_changed = 0usize;
        let mut frames_set = std::collections::BTreeSet::new();
        let mut layers_set = std::collections::BTreeSet::new();
        for (fi, frame) in self.frames.iter().enumerate() {
            for (li, layer) in frame.iter().enumerate() {
                for &p in layer {
                    if p >= 32 {
                        continue;
                    }
                    if map[p as usize] != Some(p) {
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
        self.edit("remapear paleta", move |s| {
            for frame in &mut s.frames {
                for layer in frame {
                    for p in layer.iter_mut() {
                        if *p >= 32 {
                            continue;
                        }
                        *p = match map[*p as usize] {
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
