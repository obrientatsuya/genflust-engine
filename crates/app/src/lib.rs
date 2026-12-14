//! Composition root (ENGINE_VISION2 §3.3): o único lugar que liga as impls
//! concretas (`gfx`, `assets`, `script`) ao núcleo e aos comandos do CLI.

mod analyze;
mod ascii;
mod capture;
mod commands;
mod diff;
mod filmstrip;
mod log;
mod observe;
mod profile;
mod project;
mod project_mount;
mod replay;
mod replay_format;
mod state;

pub use commands::{collect_check, execute};
pub use project::Project;
