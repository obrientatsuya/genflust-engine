//! Núcleo do editor opcional (ENGINE_VISION2 §6.4 / ENG-07-01): shell, painéis
//! e documento de sprite independentes de UI e do runtime do jogo. A UI GPUI
//! (`editor-gpui`) consome estes tipos; o CLI/headless continua sendo a verdade.

mod canvas;
mod document;
mod keymap;
mod preview;
mod shell;
mod workspace;

pub use canvas::{CanvasAction, CanvasState, MAX_ZOOM, MIN_ZOOM};
pub use document::{
    SpriteDocument, diagnose_references, open_sprite, references_sprite, validate_project,
    validate_sprite_name,
};
pub use keymap::CanvasKeymap;
pub use preview::{Preview, preview_1x, preview_scaled};
pub use shell::{Panel, ShellAction, ShellState};
pub use workspace::Workspace;
