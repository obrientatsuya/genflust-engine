//! Flags, Raw e parser de argumentos do `engine` (ENGINE_VISION2 §5).
//! Uso inválido nunca vira valor silencioso (R18): erro + exit 2.

use std::path::PathBuf;
use std::process::ExitCode;

use core::DEFAULT_SEED;

#[path = "args_net.rs"]
mod net_args;

pub(crate) fn usage() {
    eprintln!(
        "engine <run|state|log|replay|filmstrip|ascii|profile|bench|diff|check|screenshot|test|cycle|new|snapshot|api|eval|dev|rewind|playtest|why|plugin|map|status|resume|docs|examples|search|telemetry|mcp|live|assets|art|scaffold|edit|record|build|board> [flags] [args]"
    );
}

pub(crate) fn usage_error(msg: &str) -> ExitCode {
    eprintln!("{msg}");
    usage();
    ExitCode::from(2)
}

use net_args::{next_value, parse_frame_list};

pub(crate) struct Raw {
    pub(crate) format: String,
    pub(crate) seed: u64,
    pub(crate) seed_set: bool,
    pub(crate) frames: u64,
    pub(crate) frames_set: bool,
    pub(crate) frame_list: Option<Vec<u64>>,
    pub(crate) frame: Option<u64>,
    pub(crate) filter: Option<String>,
    pub(crate) full: bool,
    pub(crate) out: PathBuf,
    pub(crate) out_set: bool,
    pub(crate) record: bool,
    pub(crate) replay: Option<PathBuf>,
    pub(crate) diff: Vec<PathBuf>,
    pub(crate) overlay: bool,
    pub(crate) select: Option<u64>,
    pub(crate) window: bool,
    pub(crate) log: bool,
    pub(crate) vsync: bool,
    pub(crate) stats: bool,
    pub(crate) expect: Vec<String>,
    pub(crate) timeout_ms: Option<u64>,
    pub(crate) emit: Option<String>,
    pub(crate) budget: usize,
    pub(crate) budget_set: bool,
    pub(crate) since: bool,
    pub(crate) page: usize,
    pub(crate) theme: Option<String>,
    pub(crate) calm: bool,
    pub(crate) template: Option<String>,
    pub(crate) fps: u32,
    pub(crate) scale: u32,
    pub(crate) sound: bool,
    pub(crate) size: Option<String>,
    pub(crate) import: Option<PathBuf>,
    pub(crate) resolution: Option<String>,
    pub(crate) target: Option<String>,
    pub(crate) profile: Option<String>,
    pub(crate) net_player: u8,
    pub(crate) net_players: u8,
    pub(crate) net_bind: Option<String>,
    pub(crate) net_peers: Vec<String>,
    pub(crate) net_dht_bootstrap: Vec<String>,
    pub(crate) net_stun: Vec<String>,
    pub(crate) net_relay: Option<String>,
    pub(crate) net_turn: Option<String>,
    pub(crate) net_turn_auth: Option<(String, String)>,
    pub(crate) net_room: Option<String>,
    pub(crate) positionals: Vec<String>,
}

impl Raw {
    pub(crate) fn new() -> Self {
        Self {
            format: "toon".into(),
            seed: DEFAULT_SEED,
            seed_set: false,
            frames: 1,
            frames_set: false,
            frame_list: None,
            frame: None,
            filter: None,
            full: false,
            out: PathBuf::from("out/screenshot.png"),
            out_set: false,
            record: false,
            replay: None,
            diff: Vec::new(),
            overlay: false,
            select: None,
            window: false,
            log: false,
            vsync: true,
            stats: false,
            expect: Vec::new(),
            timeout_ms: None,
            emit: None,
            budget: 500,
            budget_set: false,
            since: false,
            page: 1,
            theme: None,
            calm: false,
            template: None,
            fps: 30,
            scale: 1,
            sound: false,
            size: None,
            import: None,
            resolution: None,
            target: None,
            profile: None,
            net_player: 0,
            net_players: 2,
            net_bind: None,
            net_peers: Vec::new(),
            net_dht_bootstrap: Vec::new(),
            net_stun: Vec::new(),
            net_relay: None,
            net_turn: None,
            net_turn_auth: None,
            net_room: None,
            positionals: Vec::new(),
        }
    }
}

pub(crate) fn parse_flag(
    raw: &mut Raw,
    arg: String,
    command: &mut Option<String>,
    args: &mut impl Iterator<Item = String>,
) -> Result<(), ExitCode> {
    match arg.as_str() {
        "run" | "state" | "log" | "replay" | "filmstrip" | "ascii" | "profile" | "bench"
        | "diff" | "check" | "screenshot" | "test" | "cycle" | "new" | "snapshot" | "api"
        | "eval" | "dev" | "rewind" | "playtest" | "why" | "plugin" | "map" | "status"
        | "resume" | "docs" | "examples" | "search" | "telemetry" | "mcp" | "live" | "assets"
        | "art" | "scaffold" | "edit" | "record" | "build" | "board" | "net" => {
            *command = Some(arg)
        }
        "--window" => raw.window = true,
        "--calm" => raw.calm = true,
        "--sound" => raw.sound = true,
        "--fps" => {
            let v = next_value(args, "--fps", "1..60")?;
            raw.fps = match v.parse::<u32>() {
                Ok(n) if (1..=60).contains(&n) => n,
                _ => return Err(usage_error(&format!("invalid --fps: {v} (use 1..60)"))),
            };
        }
        "--scale" => {
            let v = next_value(args, "--scale", "1..8")?;
            raw.scale = match v.parse::<u32>() {
                Ok(n) if (1..=8).contains(&n) => n,
                _ => return Err(usage_error(&format!("invalid --scale: {v} (use 1..8)"))),
            };
        }
        "--budget" => {
            let v = next_value(args, "--budget", "a token count")?;
            raw.budget = match v.parse::<usize>() {
                Ok(n) if n > 0 => n,
                _ => return Err(usage_error(&format!("invalid --budget: {v}"))),
            };
            raw.budget_set = true;
        }
        "--since" => {
            let v = next_value(args, "--since", "last")?;
            if v != "last" {
                return Err(usage_error(&format!("invalid --since: {v} (use last)")));
            }
            raw.since = true;
        }
        "--page" => {
            let v = next_value(args, "--page", "a page number")?;
            raw.page = match v.parse::<usize>() {
                Ok(n) if n > 0 => n,
                _ => return Err(usage_error(&format!("invalid --page: {v}"))),
            };
        }
        "--theme" => raw.theme = Some(next_value(args, "--theme", "a theme")?),
        "--template" => raw.template = Some(next_value(args, "--template", "a template")?),
        "--log" => raw.log = true,
        "--record" => raw.record = true,
        "--overlay" => raw.overlay = true,
        "--full" => raw.full = true,
        "--stats" => raw.stats = true,
        "--expect" => raw
            .expect
            .push(next_value(args, "--expect", "an expression")?),
        "--select" => {
            let v = next_value(args, "--select", "an entity id")?;
            raw.select = Some(
                v.parse()
                    .map_err(|_| usage_error(&format!("invalid --select: {v}")))?,
            );
        }
        "--filter" => {
            raw.filter = Some(next_value(args, "--filter", "a value (tag:x|name:y|id:N)")?)
        }
        "--vsync" => {
            let v = next_value(args, "--vsync", "on|off")?;
            raw.vsync = match v.as_str() {
                "on" => true,
                "off" => false,
                other => return Err(usage_error(&format!("invalid --vsync: {other}"))),
            };
        }
        "--format" => {
            let v = next_value(args, "--format", "a value")?;
            raw.format = match v.as_str() {
                "toon" | "json" | "text" => v,
                other => return Err(usage_error(&format!("invalid --format: {other}"))),
            };
        }
        "--emit" => {
            let v = next_value(args, "--emit", "api|d.luau|editor|docs")?;
            raw.emit = match v.as_str() {
                "api" | "d.luau" | "editor" | "docs" => Some(v),
                other => return Err(usage_error(&format!("invalid --emit: {other}"))),
            };
        }
        other @ ("--player" | "--players" | "--bind" | "--peer" | "--dht-bootstrap" | "--stun"
        | "--relay" | "--turn" | "--turn-user" | "--turn-pass" | "--room") => {
            net_args::parse(raw, other, args)?;
        }
        "--seed" => {
            let v = next_value(args, "--seed", "a value")?;
            raw.seed = v
                .parse()
                .map_err(|_| usage_error(&format!("invalid --seed: {v}")))?;
            raw.seed_set = true;
        }
        "--timeout" => {
            let v = next_value(args, "--timeout", "milliseconds")?;
            raw.timeout_ms = Some(
                v.parse()
                    .map_err(|_| usage_error(&format!("invalid --timeout: {v}")))?,
            );
        }
        "--frames" => {
            let v = next_value(args, "--frames", "a value")?;
            let as_list = v.contains(',') || command.as_deref() == Some("filmstrip");
            if as_list {
                raw.frame_list = Some(
                    parse_frame_list(&v)
                        .map_err(|e| usage_error(&format!("invalid --frames: {v}: {e}")))?,
                );
                raw.frames_set = true;
            } else {
                match v.parse::<u64>() {
                    Ok(n) if n >= 1 => {
                        raw.frames = n;
                        raw.frames_set = true;
                    }
                    _ => return Err(usage_error(&format!("invalid --frames: {v}"))),
                }
            }
        }
        "--frame" => {
            let v = next_value(args, "--frame", "a value")?;
            raw.frame = Some(
                v.parse()
                    .map_err(|_| usage_error(&format!("invalid --frame: {v}")))?,
            );
        }
        "--size" => raw.size = Some(next_value(args, "--size", "WxH")?),
        "--import" => {
            raw.import = Some(PathBuf::from(next_value(
                args,
                "--import",
                "a .psd or .png file",
            )?));
        }
        "--resolution" => {
            raw.resolution = Some(next_value(args, "--resolution", "WxH")?);
        }
        "--target" => {
            raw.target = Some(next_value(args, "--target", "linux|windows")?);
        }
        "--profile" => {
            raw.profile = Some(next_value(args, "--profile", "dev|release")?);
        }
        "--out" => {
            raw.out = PathBuf::from(next_value(args, "--out", "a value")?);
            raw.out_set = true;
        }
        other if other.starts_with("--") => {
            return Err(usage_error(&format!("unknown flag: {other}")));
        }
        other => raw.positionals.push(other.to_string()),
    }
    Ok(())
}
