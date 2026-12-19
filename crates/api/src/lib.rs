//! Contratos e tipos públicos da engine (AGENTS.md §2, ENGINE_VISION2 §3.3).
//!
//! Zero implementação de capacidade: só traits e tipos compartilhados.

mod command;
mod contracts;
mod editor;
mod error;
mod formatter;
mod observe;
mod sprite;

pub use command::Command;
pub use contracts::{AssetLoader, AudioSink, EventSink, InputSource, Renderer};
pub use editor::{
    AssetSelection, EditorCommand, EditorContext, EditorPanel, EditorPanelRow, EditorTool,
};
pub use error::EngineError;
pub use formatter::{Formatter, Value};
pub use observe::{Fx, FxSignal, ObservationEvent, Panel, PanelContext, PanelLine};
pub use sprite::Sprite;

/// Resolução interna fixa (ENGINE_VISION2 §2.2): 320×180, paleta de 32 cores.
pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 180;
pub const PALETTE_SIZE: usize = 32;
/// Índice sentinela de pixel transparente (fora da paleta 0..31). PNG guarda
/// alpha 0; o raster pula o pixel, preservando o framebuffer.
pub const TRANSPARENT: u8 = 255;

/// Timestep fixo: 60Hz (ENGINE_VISION2 §3.2).
pub const TICK_DT: f64 = 1.0 / 60.0;
