//! Flags, Raw e parser de argumentos do `engine` (ENGINE_VISION2 §5).
//! Uso inválido nunca vira valor silencioso (R18): erro + exit 2.

use std::path::PathBuf;
use std::process::ExitCode;

use core::DEFAULT_SEED;

pub(crate) fn usage() {
    eprintln!(
        "engine <run|state|log|replay|filmstrip|ascii|profile|bench|diff|check|screenshot|test|cycle|new|snapshot|api|eval|dev|rewind|playtest|why|plugin|map|status|resume|docs|examples|search|telemetry|mcp|live|assets|art|scaffold|edit|record> [flags] [args]"
    );
}

pub(crate) fn usage_error(msg: &str) -> ExitCode {
    eprintln!("{msg}");
    usage();
    ExitCode::from(2)
}

fn parse_frame_list(value: &str) -> Result<Vec<u64>, String> {
    let mut frames = Vec::new();
    for part in value.split(',') {
        let frame = part
            .trim()
            .parse::<u64>()
            .map_err(|_| format!("frame inválido: {part}"))?;
        frames.push(frame);
    }
    if frames.is_empty() {
        return Err("lista de frames vazia".to_string());
    }
    Ok(frames)
}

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
            positionals: Vec::new(),
        }
    }
}

fn next_value(
    args: &mut impl Iterator<Item = String>,
    flag: &str,
    what: &str,
) -> Result<String, ExitCode> {
    args.next()
        .ok_or_else(|| usage_error(&format!("{flag} exige {what}")))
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
        | "art" | "scaffold" | "edit" | "record" => *command = Some(arg),
        "--window" => raw.window = true,
        "--calm" => raw.calm = true,
        "--sound" => raw.sound = true,
        "--fps" => {
            let v = next_value(args, "--fps", "1..60")?;
            raw.fps = match v.parse::<u32>() {
                Ok(n) if (1..=60).contains(&n) => n,
                _ => return Err(usage_error(&format!("--fps inválido: {v} (use 1..60)"))),
            };
        }
        "--scale" => {
            let v = next_value(args, "--scale", "1..8")?;
            raw.scale = match v.parse::<u32>() {
                Ok(n) if (1..=8).contains(&n) => n,
                _ => return Err(usage_error(&format!("--scale inválido: {v} (use 1..8)"))),
            };
        }
        "--budget" => {
            let v = next_value(args, "--budget", "um número de tokens")?;
            raw.budget = match v.parse::<usize>() {
                Ok(n) if n > 0 => n,
                _ => return Err(usage_error(&format!("--budget inválido: {v}"))),
            };
            raw.budget_set = true;
        }
        "--since" => {
            let v = next_value(args, "--since", "last")?;
            if v != "last" {
                return Err(usage_error(&format!("--since inválido: {v} (use last)")));
            }
            raw.since = true;
        }
        "--page" => {
            let v = next_value(args, "--page", "um número de página")?;
            raw.page = match v.parse::<usize>() {
                Ok(n) if n > 0 => n,
                _ => return Err(usage_error(&format!("--page inválido: {v}"))),
            };
        }
        "--theme" => raw.theme = Some(next_value(args, "--theme", "um tema")?),
        "--template" => raw.template = Some(next_value(args, "--template", "um template")?),
        "--log" => raw.log = true,
        "--record" => raw.record = true,
        "--overlay" => raw.overlay = true,
        "--full" => raw.full = true,
        "--stats" => raw.stats = true,
        "--expect" => raw
            .expect
            .push(next_value(args, "--expect", "uma expressão")?),
        "--select" => {
            let v = next_value(args, "--select", "um id de entidade")?;
            raw.select = Some(
                v.parse()
                    .map_err(|_| usage_error(&format!("--select inválido: {v}")))?,
            );
        }
        "--filter" => {
            raw.filter = Some(next_value(
                args,
                "--filter",
                "um valor (tag:x|name:y|id:N)",
            )?)
        }
        "--vsync" => {
            let v = next_value(args, "--vsync", "on|off")?;
            raw.vsync = match v.as_str() {
                "on" => true,
                "off" => false,
                other => return Err(usage_error(&format!("--vsync inválido: {other}"))),
            };
        }
        "--format" => {
            let v = next_value(args, "--format", "um valor")?;
            raw.format = match v.as_str() {
                "toon" | "json" | "text" => v,
                other => return Err(usage_error(&format!("--format inválido: {other}"))),
            };
        }
        "--emit" => {
            let v = next_value(args, "--emit", "api|d.luau|editor|docs")?;
            raw.emit = match v.as_str() {
                "api" | "d.luau" | "editor" | "docs" => Some(v),
                other => return Err(usage_error(&format!("--emit inválido: {other}"))),
            };
        }
        "--seed" => {
            let v = next_value(args, "--seed", "um valor")?;
            raw.seed = v
                .parse()
                .map_err(|_| usage_error(&format!("--seed inválido: {v}")))?;
            raw.seed_set = true;
        }
        "--timeout" => {
            let v = next_value(args, "--timeout", "milissegundos")?;
            raw.timeout_ms = Some(
                v.parse()
                    .map_err(|_| usage_error(&format!("--timeout inválido: {v}")))?,
            );
        }
        "--frames" => {
            let v = next_value(args, "--frames", "um valor")?;
            let as_list = v.contains(',') || command.as_deref() == Some("filmstrip");
            if as_list {
                raw.frame_list = Some(
                    parse_frame_list(&v)
                        .map_err(|e| usage_error(&format!("--frames inválido: {e}")))?,
                );
                raw.frames_set = true;
            } else {
                match v.parse::<u64>() {
                    Ok(n) if n >= 1 => {
                        raw.frames = n;
                        raw.frames_set = true;
                    }
                    _ => return Err(usage_error(&format!("--frames inválido: {v}"))),
                }
            }
        }
        "--frame" => {
            let v = next_value(args, "--frame", "um valor")?;
            raw.frame = Some(
                v.parse()
                    .map_err(|_| usage_error(&format!("--frame inválido: {v}")))?,
            );
        }
        "--out" => {
            raw.out = PathBuf::from(next_value(args, "--out", "um valor")?);
            raw.out_set = true;
        }
        other if other.starts_with("--") => {
            return Err(usage_error(&format!("flag desconhecida: {other}")));
        }
        other => raw.positionals.push(other.to_string()),
    }
    Ok(())
}
