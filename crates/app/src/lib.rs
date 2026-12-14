//! Composition root (ENGINE_VISION2 §3.3): o único lugar que liga as impls
//! concretas (`gfx`, `assets`, `script`) ao núcleo e aos comandos do CLI.

mod analyze;
mod commands;
mod log;
mod observe;
mod project;
mod state;

pub use commands::{collect_check, execute};
pub use project::Project;
