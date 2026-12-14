//! Composition root (ENGINE_VISION2 §3.3): o único lugar que liga as impls
//! concretas (`gfx`, `assets`, `script`) ao núcleo e aos comandos do CLI.

mod analyze;
mod ascii;
mod capture;
mod check;
mod commands;
mod cycle;
mod diff;
mod expect;
mod filmstrip;
mod log;
mod newcmd;
mod observe;
mod overlay;
mod profile;
mod project;
mod project_io;
mod project_mount;
mod replay;
mod replay_format;
mod snapshot;
mod snapshotcmd;
mod state;
mod testcmd;

pub use check::collect_check;
pub use commands::execute;
pub use project::Project;
pub use snapshot::ProjectSnapshot;
