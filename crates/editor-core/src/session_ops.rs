//! Operações de estado da sessão (ferramenta, seleção ativa, camadas).
use std::path::Path;

use crate::document::SpriteDocument;
use crate::selection::Selection;
use crate::session::{EditSession, Tool};
use api::{EngineError, TRANSPARENT};
use assets::{Layer, valid_name};
use gfx::Palette;

impl EditSession {
    /// Create a blank sprite (1 frame); the PNG is created by `save`.
    pub fn create_blank(
        root: &Path,
        name: &str,
        width: u32,
        height: u32,
    ) -> Result<Self, EngineError> {
        Self::create_blank_frames(root, name, width, height, 1)
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.cancel_gesture();
        self.tool = tool;
    }

    pub fn set_color(&mut self, index: u8) -> Result<(), EngineError> {
        if index as usize >= self.doc.palette.len() {
            return Err(EngineError::new(
                "E153",
                format!(
                    "colour {index} outside project palette (0..{})",
                    self.doc.palette.len().saturating_sub(1)
                ),
                "use an existing palette index or add a color explicitly",
            ));
        }
        self.color = index;
        Ok(())
    }

    pub fn clear_selection(&mut self) {
        self.cancel_gesture();
        self.selection = None;
    }

    pub fn select(&mut self, selection: Selection) {
        self.selection = Some(selection);
    }

    pub fn set_active_layer(&mut self, index: usize) -> Result<(), EngineError> {
        if index >= self.layers.len() {
            return Err(EngineError::new(
                "E153",
                format!("layer {index} does not exist"),
                "use an index in 0..layers-1",
            ));
        }
        self.cancel_gesture();
        self.active_layer = index;
        Ok(())
    }

    pub fn set_active_frame(&mut self, index: usize) -> Result<(), EngineError> {
        if index >= self.frames.len() {
            return Err(EngineError::new(
                "E153",
                format!("frame {index} does not exist"),
                "use an index in 0..frames-1",
            ));
        }
        // Troca de documento/frame durante operação pendente cancela o gesto.
        self.cancel_gesture();
        self.active_frame = index;
        self.sync_document();
        Ok(())
    }

    pub fn cancel_gesture(&mut self) -> bool {
        let Some(pending) = self.pending.take() else {
            return false;
        };
        self.restore(pending.before);
        true
    }

    pub fn set_history_limit(&mut self, bytes: usize) {
        self.history.set_limit(bytes);
    }

    pub fn validate_new_layer_name(&self, name: &str) -> Result<(), EngineError> {
        if !valid_name(name) {
            return Err(EngineError::new(
                "E153",
                format!("invalid layer name: {name:?}"),
                "use lower_snake_case (a-z, 0-9, _ or -)",
            ));
        }
        if self.layers.iter().any(|l| l.name == name) {
            return Err(EngineError::new(
                "E153",
                format!("duplicate layer: {name}"),
                "choose a unique layer name",
            ));
        }
        Ok(())
    }

    pub fn palette(&self) -> &Palette {
        &self.doc.palette
    }
}

pub(crate) fn normalise_durations(existing: &[u32], frames: usize) -> Vec<u32> {
    if existing.is_empty() {
        return Vec::new();
    }
    let mut out = vec![1u32; frames];
    for (i, slot) in out.iter_mut().enumerate() {
        if let Some(&value) = existing.get(i) {
            *slot = value.max(1);
        }
    }
    out
}

type LayersAndFrames = (Vec<Layer>, Vec<Vec<Vec<u8>>>);

pub(crate) fn load_layers(
    root: &Path,
    doc: &SpriteDocument,
) -> Result<LayersAndFrames, EngineError> {
    let len = (doc.width as usize) * (doc.height as usize);
    if doc.meta.layers.is_empty() {
        let layer = Layer {
            name: "base".into(),
            visible: true,
        };
        let mut pixels = doc.pixels.clone();
        pixels.resize(len, TRANSPARENT);
        return Ok((vec![layer], vec![vec![pixels]]));
    }
    let layers = doc.meta.layers.clone();
    let frames_count = doc.meta.frames.max(1) as usize;
    let mut frames = Vec::with_capacity(frames_count);
    for frame in 0..frames_count {
        let mut frame_layers = Vec::with_capacity(layers.len());
        for layer in &layers {
            let rel = format!("layers/{}/f{frame}_{}.png", doc.name, layer.name);
            let path = root.join("assets").join(&rel);
            if !path.is_file() {
                return Err(EngineError::new(
                    "E155",
                    format!("missing layer: {rel}"),
                    "reopen the asset in the editor and save to regenerate layers, or remove [[layer]] from the sidecar",
                )
                .at(format!("assets/{rel}"), 0));
            }
            let sprite = assets::load_png(&path, &doc.palette)?;
            if sprite.width != doc.width || sprite.height != doc.height {
                return Err(EngineError::new(
                    "E155",
                    format!(
                        "layer {rel} is {}x{}; expected {}x{}",
                        sprite.width, sprite.height, doc.width, doc.height
                    ),
                    "regenerate layers from the editor (same sprite size)",
                )
                .at(format!("assets/{rel}"), 0));
            }
            frame_layers.push(sprite.pixels);
        }
        frames.push(frame_layers);
    }
    Ok((layers, frames))
}
