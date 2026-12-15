//! Timeline, onion skin e preview por ticks (ENG-07-07): preview usa o mesmo
//! avaliador `assets::sample_animation` do runtime.
use api::EngineError;
use assets::{Animation, FrameSample, LoopMode, TimelineTag};

use crate::preview::{Preview, preview_scaled};
use crate::session::{EditSession, OnionSkin};

#[derive(Debug, Clone, PartialEq)]
pub struct OnionLayer {
    pub offset: i32,
    pub pixels: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimelinePreview {
    pub sample: FrameSample,
    pub preview: Preview,
}

fn tl_err(msg: impl Into<String>, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

impl EditSession {
    pub fn add_timeline_tag(
        &mut self,
        name: &str,
        from: u32,
        to: u32,
        mode: LoopMode,
    ) -> Result<(), EngineError> {
        if name.is_empty() || !assets::valid_name(name) {
            return Err(tl_err(
                format!("nome de tag inválido: {name:?}"),
                "use lower_snake_case sem espaços",
            ));
        }
        if self.doc.meta.timeline.iter().any(|t| t.name == name) {
            return Err(tl_err(
                format!("tag duplicada: {name}"),
                "escolha outro nome ou edite a tag existente",
            ));
        }
        if to < from || to as usize >= self.frames.len() {
            return Err(tl_err(
                format!(
                    "tag '{name}' inválida: {from}..={to} com {} frame(s)",
                    self.frames.len()
                ),
                "use from <= to e to < frames",
            ));
        }
        let owned = name.to_string();
        self.edit("adicionar tag", move |s| {
            s.doc.meta.timeline.push(TimelineTag {
                name: owned,
                from,
                to,
                mode,
            });
            Ok(())
        })
    }

    pub fn update_timeline_tag(
        &mut self,
        name: &str,
        from: u32,
        to: u32,
        mode: LoopMode,
    ) -> Result<(), EngineError> {
        let index = self
            .doc
            .meta
            .timeline
            .iter()
            .position(|t| t.name == name)
            .ok_or_else(|| {
                tl_err(
                    format!("tag não encontrada: {name}"),
                    "use uma tag existente",
                )
            })?;
        if to < from || to as usize >= self.frames.len() {
            return Err(tl_err(
                format!(
                    "tag '{name}' inválida: {from}..={to} com {} frame(s)",
                    self.frames.len()
                ),
                "use from <= to e to < frames",
            ));
        }
        self.edit("editar tag", move |s| {
            let tag = &mut s.doc.meta.timeline[index];
            tag.from = from;
            tag.to = to;
            tag.mode = mode;
            Ok(())
        })
    }

    pub fn remove_timeline_tag(&mut self, name: &str) -> Result<(), EngineError> {
        let index = self
            .doc
            .meta
            .timeline
            .iter()
            .position(|t| t.name == name)
            .ok_or_else(|| {
                tl_err(
                    format!("tag não encontrada: {name}"),
                    "use uma tag existente",
                )
            })?;
        self.edit("remover tag", move |s| {
            s.doc.meta.timeline.remove(index);
            Ok(())
        })
    }

    pub fn set_animation(
        &mut self,
        name: &str,
        from: u32,
        to: u32,
        fps: u32,
        mode: LoopMode,
    ) -> Result<(), EngineError> {
        if name.is_empty() || !assets::valid_name(name) {
            return Err(tl_err(
                format!("nome de animação inválido: {name:?}"),
                "use lower_snake_case sem espaços",
            ));
        }
        if fps == 0 || to < from || to as usize >= self.frames.len() {
            return Err(tl_err(
                format!(
                    "animação '{name}' inválida: {from}..={to}@{fps}fps com {} frame(s)",
                    self.frames.len()
                ),
                "use fps > 0, from <= to e to < frames",
            ));
        }
        let owned = name.to_string();
        self.edit("editar animação", move |s| {
            if let Some(existing) = s.doc.meta.animations.iter_mut().find(|a| a.name == owned) {
                existing.from = from;
                existing.to = to;
                existing.fps = fps;
                existing.mode = mode;
            } else {
                s.doc.meta.animations.push(Animation {
                    name: owned,
                    from,
                    to,
                    fps,
                    mode,
                });
            }
            Ok(())
        })
    }

    pub fn set_onion(&mut self, onion: OnionSkin) {
        self.onion = onion;
    }

    /// Camadas de onion skin (offsets negativos = anteriores). Nunca entra na
    /// composição salva/exportada; é só sobreposição de preview.
    pub fn onion_layers(&self) -> Vec<OnionLayer> {
        if !self.onion.enabled {
            return Vec::new();
        }
        let mut out = Vec::new();
        let current = self.active_frame as i32;
        for step in (1..=self.onion.prev).rev() {
            let frame = current - step as i32;
            if frame >= 0 {
                out.push(OnionLayer {
                    offset: -(step as i32),
                    pixels: self.composite(frame as usize),
                });
            }
        }
        for step in 1..=self.onion.next {
            let frame = current + step as i32;
            if (frame as usize) < self.frames.len() {
                out.push(OnionLayer {
                    offset: step as i32,
                    pixels: self.composite(frame as usize),
                });
            }
        }
        out
    }

    /// Preview do frame correspondente ao tick global usando o avaliador
    /// compartilhado com o jogo.
    pub fn preview_at_tick(
        &self,
        animation: Option<&str>,
        tick: u64,
    ) -> Result<TimelinePreview, EngineError> {
        let sample = assets::sample_animation(&self.doc.meta, animation, tick)?;
        let frame = sample.frame as usize;
        if frame >= self.frames.len() {
            return Err(tl_err(
                format!(
                    "animação referencia frame {frame}, mas o documento tem {} frame(s)",
                    self.frames.len()
                ),
                "edite [[animation]]/frames para manter referências válidas",
            ));
        }
        Ok(TimelinePreview {
            sample,
            preview: Preview {
                width: self.width(),
                height: self.height(),
                pixels: self.composite(frame),
            },
        })
    }

    pub fn preview_at_tick_scaled(
        &self,
        animation: Option<&str>,
        tick: u64,
        zoom: u32,
    ) -> Result<Preview, EngineError> {
        let tl = self.preview_at_tick(animation, tick)?;
        let doc = crate::document::SpriteDocument {
            name: self.doc.name.clone(),
            png_path: self.doc.png_path.clone(),
            sidecar_path: self.doc.sidecar_path.clone(),
            width: tl.preview.width,
            height: tl.preview.height,
            pixels: tl.preview.pixels,
            meta: self.doc.meta.clone(),
            palette: self.doc.palette.clone(),
            revision: self.doc.revision.clone(),
        };
        preview_scaled(&doc, zoom)
    }
}
