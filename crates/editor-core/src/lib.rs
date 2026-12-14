//! Núcleo do editor opcional (ENGINE_VISION2 §6.4 / ENG-07-01): shell, painéis
//! e documento de sprite independentes de UI e do runtime do jogo. A UI GPUI
//! (`editor-gpui`) consome estes tipos; o CLI/headless continua sendo a verdade.

mod document;
mod shell;
mod workspace;

pub use document::{
    SpriteDocument, diagnose_references, open_sprite, references_sprite, validate_project,
    validate_sprite_name,
};
pub use shell::{Panel, ShellAction, ShellState};
pub use workspace::Workspace;
