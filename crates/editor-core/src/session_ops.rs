//! Operações de estado da sessão (ferramenta, seleção ativa, camadas).
use std::path::Path;

use crate::document::{SpriteDocument, project_palette, validate_project, validate_sprite_name};
use crate::history::History;
use crate::pixels::Symmetry;
use crate::selection::Selection;
use crate::session::{EditSession, OnionSkin, Tool};
use api::{EngineError, TRANSPARENT};
use assets::{AssetMeta, Layer, valid_name};
use gfx::Palette;

impl EditSession {
    /// Cria um sprite em branco em memória; o PNG só existe após `save`,
    /// substituindo o placeholder do runtime pelo mesmo nome (ENG-07-11-S04).
    pub fn create_blank(
        root: &Path,
        name: &str,
        width: u32,
        height: u32,
    ) -> Result<Self, EngineError> {
        validate_project(root)?;
        validate_sprite_name(name)?;
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            return Err(EngineError::new(
                "E153",
                format!("invalid sprite size: {width}x{height}"),
                "use dimensions between 1 and 4096",
            ));
        }
        let palette = project_palette(root)?;
        let len = (width as usize) * (height as usize);
        let png_path = root.join("assets").join(format!("{name}.png"));
        let sidecar_path = png_path.with_extension("toml");
        let doc = SpriteDocument {
            name: name.to_string(),
            png_path,
            sidecar_path,
            width,
            height,
            pixels: vec![TRANSPARENT; len],
            meta: AssetMeta {
                frames: 1,
                fps: 8,
                ..AssetMeta::default()
            },
            palette,
            revision: String::new(),
        };
        let layer = Layer {
            name: "base".into(),
            visible: true,
        };
        Ok(Self {
            root: root.to_path_buf(),
            doc,
            layers: vec![layer],
            frames: vec![vec![vec![TRANSPARENT; len]]],
            active_frame: 0,
            active_layer: 0,
            selection: None,
            tool: Tool::Pencil,
            color: 1,
            symmetry: Symmetry::default(),
            history: History::new(),
            clipboard: None,
            onion: OnionSkin::default(),
            move_fill: TRANSPARENT,
            warnings: Vec::new(),
            palette_dirty: false,
            last_scope: None,
            pending: None,
        })
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.cancel_gesture();
        self.tool = tool;
    }

    pub fn set_color(&mut self, index: u8) -> Result<(), EngineError> {
        if index >= 32 {
            return Err(EngineError::new(
                "E153",
                format!("colour {index} outside project palette (0..31)"),
                "use an existing index in 0..31 or edit the palette explicitly",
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
