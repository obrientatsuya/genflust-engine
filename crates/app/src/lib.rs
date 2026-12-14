//! Composition root (ENGINE_VISION2 §3.3): o único lugar que liga as impls
//! concretas (`gfx`, `assets`, `script`) ao núcleo e aos comandos do CLI.

mod analyze;
mod api_cmd;
mod ascii;
mod capture;
mod check;
mod commands;
mod cycle;
mod datagraph;
mod devcmd;
mod diff;
mod evalcmd;
mod expect;
mod filmstrip;
mod fingerprint;
mod gitcheckpoint;
mod invariants;
mod invariants_expr;
mod invariants_parse;
mod lints;
mod lints_api;
mod lints_tokens;
mod log;
mod newcmd;
mod observe;
mod overlay;
mod playtest;
mod plugincmd;
mod plugins;
mod profile;
mod project;
mod project_io;
mod project_mount;
mod replay;
mod replay_format;
mod rewind;
mod rewindcmd;
mod session;
mod snapshot;
mod snapshotcmd;
mod state;
mod suggest;
mod testcmd;
mod why;
mod why_audio;
mod why_comm;
mod why_view;

pub use check::collect_check;
pub use commands::execute;
pub use project::Project;
pub use session::{
    LocalServer, PROTOCOL_VERSION, Request, Response, Session, SessionError, request,
};
pub use snapshot::ProjectSnapshot;
