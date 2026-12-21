//! Composition root (ENGINE_VISION2 §3.3): o único lugar que liga as impls
//! concretas (`gfx`, `assets`, `script`) ao núcleo e aos comandos do CLI.

mod analyze;
mod api_cmd;
mod art_cmd;
mod ascii;
mod assets_cmd;
mod board;
mod board_parse;
mod budget;
mod build_cmd;
mod build_pack;
mod capture;
mod check;
mod commands;
pub mod context_data;
mod cycle;
mod datagraph;
mod devcmd;
mod diff;
mod dispatch;
mod docs_cmd;
mod edit_cmd;
mod evalcmd;
mod expect;
mod filmstrip;
mod fingerprint;
mod gitcheckpoint;
mod invariants;
mod invariants_expr;
mod invariants_parse;
mod journal;
mod lints;
mod lints_api;
mod lints_tokens;
mod live_cmd;
#[cfg(feature = "editor")]
mod live_diff;
#[cfg(feature = "editor")]
mod live_feed;
mod live_scrub;
#[cfg(feature = "editor")]
mod live_window;
mod log;
mod lsp;
mod map_cmd;
mod mcp_backend;
mod mcp_clients;
mod mcp_cmd;
mod mcp_tools;
mod mcp_tools_extra;
mod mcp_tools_util;
mod mcp_workflow;
mod native_host;
#[cfg(feature = "net")]
mod net_adapter;
mod net_cli;
#[cfg(feature = "net")]
mod net_p2p;
#[cfg(feature = "net")]
mod net_runtime;
mod newcmd;
mod observe;
mod overlay;
mod pak_meta;
mod playtest;
mod playtest_repro;
mod playtest_trace;
mod plugincmd;
mod plugins;
mod profile;
mod project;
mod project_io;
mod project_mount;
mod record;
mod record_gif;
mod record_mp4;
mod replay;
mod replay_format;
mod rewind;
mod rewindcmd;
mod scaffold_cmd;
mod search_cmd;
mod session;
mod snapshot;
mod snapshotcmd;
mod state;
mod suggest;
mod telemetry;
mod templates;
mod testcmd;
mod why;
mod why_audio;
mod why_comm;
mod why_view;

pub use check::collect_check;
pub use commands::execute;
pub use live_scrub::{MAX_SCRUB_CHECKPOINTS, ScrubReport, Scrubber};
pub use native_host::{NativeLifecycleEvent, NativePhase, NativePluginHost};
#[cfg(feature = "net")]
pub use net_adapter::ProjectSim;
#[cfg(feature = "net")]
pub use net_p2p::{P2pConfig, bind_p2p};
#[cfg(feature = "net")]
pub use net_runtime::NetRuntime;
pub use playtest::{PlaytestResult, Symptom, execute as playtest_execute};
pub use project::Project;
pub use record::{RecordFormat, RecordOptions, RecordedClip, run_options};
pub use session::{
    LocalServer, PROTOCOL_VERSION, Request, Response, Session, SessionError, request,
};
pub use snapshot::ProjectSnapshot;
