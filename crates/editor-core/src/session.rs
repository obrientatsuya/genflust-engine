//! Sessão de edição (ENG-07-03..11): documento + camadas/frames + ferramenta
//! ativa + seleção + histórico, tudo puro e testável sem abrir janela.
use std::path::{Path, PathBuf};

use api::{EngineError, TRANSPARENT};
use assets::Layer;

use crate::SpriteDocument;
use crate::document::open_sprite;
use crate::history::{History, SessionSnapshot};
use crate::pixels::Symmetry;
use crate::selection::{Clipboard, Selection};
use crate::session_ops::{load_layers, normalise_durations};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Pencil,
    Eraser,
    Eyedropper,
    Line,
    Rect,
    RectFilled,
    Ellipse,
    EllipseFilled,
    Bucket,
    Select,
    Move,
}

impl Tool {
    pub fn label(self) -> &'static str {
        match self {
            Tool::Pencil => "Lápis",
            Tool::Eraser => "Borracha",
            Tool::Eyedropper => "Conta-gotas",
            Tool::Line => "Linha",
            Tool::Rect => "Retângulo",
            Tool::RectFilled => "Retângulo cheio",
            Tool::Ellipse => "Elipse",
            Tool::EllipseFilled => "Elipse cheia",
            Tool::Bucket => "Balde",
            Tool::Select => "Seleção",
            Tool::Move => "Mover",
        }
    }

    pub fn all() -> [Tool; 11] {
        [
            Tool::Pencil,
            Tool::Eraser,
            Tool::Eyedropper,
            Tool::Line,
            Tool::Rect,
            Tool::RectFilled,
            Tool::Ellipse,
            Tool::EllipseFilled,
            Tool::Bucket,
            Tool::Select,
            Tool::Move,
        ]
    }

    pub fn is_shape(self) -> bool {
        matches!(
            self,
            Tool::Line | Tool::Rect | Tool::RectFilled | Tool::Ellipse | Tool::EllipseFilled
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnionSkin {
    pub enabled: bool,
    pub prev: u32,
    pub next: u32,
}

impl Default for OnionSkin {
    fn default() -> Self {
        Self {
            enabled: false,
            prev: 1,
            next: 0,
        }
    }
}

/// Operação em andamento (um gesto = uma entrada de histórico ou cancelado).
#[derive(Debug, Clone)]
pub(crate) struct PendingGesture {
    pub label: String,
    pub before: SessionSnapshot,
    pub tool: Tool,
    pub start: (i32, i32),
    pub last: (i32, i32),
    pub base_pixels: Vec<u8>,
    pub base_selection: Option<Selection>,
}

#[derive(Debug, Clone)]
pub struct EditSession {
    pub root: PathBuf,
    pub doc: SpriteDocument,
    pub layers: Vec<Layer>,
    /// `[frame][layer][pixel]`; ordem de `layers` é de baixo para cima.
    pub frames: Vec<Vec<Vec<u8>>>,
    pub active_frame: usize,
    pub active_layer: usize,
    pub selection: Option<Selection>,
    pub tool: Tool,
    pub color: u8,
    pub symmetry: Symmetry,
    pub history: History,
    pub clipboard: Option<Clipboard>,
    pub onion: OnionSkin,
    /// Cor usada para preencher a origem ao mover seleção (padrão transparente).
    pub move_fill: u8,
    pub warnings: Vec<String>,
    pub palette_dirty: bool,
    pub last_scope: Option<crate::palette_ops::ChangeScope>,
    pub(crate) pending: Option<PendingGesture>,
}

impl EditSession {
    pub fn open(root: &Path, name: &str) -> Result<Self, EngineError> {
        let doc = open_sprite(root, name)?;
        let (layers, frames) = load_layers(root, &doc)?;
        let mut session = Self {
            root: root.to_path_buf(),
            doc,
            layers,
            frames,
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
        };
        session.sync_document();
        Ok(session)
    }

    pub fn width(&self) -> u32 {
        self.doc.width
    }

    pub fn height(&self) -> u32 {
        self.doc.height
    }

    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn active_pixels(&self) -> &[u8] {
        &self.frames[self.active_frame][self.active_layer]
    }

    pub fn active_pixels_mut(&mut self) -> &mut [u8] {
        &mut self.frames[self.active_frame][self.active_layer]
    }

    /// Composição visível de um frame: camadas de baixo para cima, ignorando
    /// pixels transparentes e camadas ocultas.
    pub fn composite(&self, frame: usize) -> Vec<u8> {
        let len = (self.width() as usize) * (self.height() as usize);
        let mut out = vec![TRANSPARENT; len];
        let Some(frame_layers) = self.frames.get(frame) else {
            return out;
        };
        for (index, layer) in self.layers.iter().enumerate() {
            if !layer.visible {
                continue;
            }
            let Some(source) = frame_layers.get(index) else {
                continue;
            };
            for (dst, &src) in out.iter_mut().zip(source.iter()) {
                if src != TRANSPARENT {
                    *dst = src;
                }
            }
        }
        out
    }

    /// Composição do frame ativo (preview/exportação usam a mesma função).
    pub fn composite_active(&self) -> Vec<u8> {
        self.composite(self.active_frame)
    }

    pub fn sync_document(&mut self) {
        self.doc.pixels = self.composite_active();
        self.doc.meta.frames = self.frames.len() as u32;
        self.doc.meta.layers = self.layers.clone();
        if self.frames.len() > 1 {
            self.doc.meta.frame_width = Some(self.width());
            self.doc.meta.frame_height = Some(self.height());
        } else {
            self.doc.meta.frame_width = None;
            self.doc.meta.frame_height = None;
        }
        self.doc.meta.frame_durations =
            normalise_durations(&self.doc.meta.frame_durations, self.frames.len());
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        SessionSnapshot {
            layers: self.layers.clone(),
            frames: self.frames.clone(),
            active_frame: self.active_frame,
            active_layer: self.active_layer,
            selection: self.selection,
            meta: self.doc.meta.clone(),
            palette: self.doc.palette.clone(),
            color: self.color,
            symmetry: self.symmetry.clone(),
        }
    }

    pub fn restore(&mut self, snapshot: SessionSnapshot) {
        self.layers = snapshot.layers;
        self.frames = snapshot.frames;
        self.active_frame = snapshot
            .active_frame
            .min(self.frames.len().saturating_sub(1));
        self.active_layer = snapshot
            .active_layer
            .min(self.layers.len().saturating_sub(1));
        self.selection = snapshot.selection;
        self.doc.meta = snapshot.meta;
        self.doc.palette = snapshot.palette;
        self.color = snapshot.color;
        self.symmetry = snapshot.symmetry;
        self.pending = None;
        self.doc.pixels = self.composite_active();
    }

    /// Executa uma edição como comando único de histórico (undo/redo).
    pub fn edit<R>(
        &mut self,
        label: &str,
        f: impl FnOnce(&mut Self) -> Result<R, EngineError>,
    ) -> Result<R, EngineError> {
        let before = self.snapshot();
        let result = match f(self) {
            Ok(r) => r,
            Err(e) => {
                self.restore(before);
                return Err(e);
            }
        };
        let after = self.snapshot();
        if before != after
            && let Err(err) = self.history.record(label, &before, &after)
        {
            self.restore(before);
            return Err(err);
        }
        self.sync_document();
        Ok(result)
    }

    pub fn undo(&mut self) -> Option<String> {
        self.cancel_gesture();
        let (label, snapshot) = self.history.undo()?;
        self.restore(snapshot);
        Some(label)
    }

    pub fn redo(&mut self) -> Option<String> {
        self.cancel_gesture();
        let (label, snapshot) = self.history.redo()?;
        self.restore(snapshot);
        Some(label)
    }
}
