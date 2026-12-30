//! Parse final de comandos/posicionais para cli::Cli.
use std::path::PathBuf;
use std::process::ExitCode;

use crate::args_flags::{Raw, parse_flag, usage_error};

/// Parseia `args` em `cli::Cli`; exit 2 em uso inválido.
pub fn parse(iter: impl Iterator<Item = String>) -> Result<cli::Cli, ExitCode> {
    // Help/banner sao comandos imediatos: stdout, exit 0, sem tocar no projeto.
    let mut argv: Vec<String> = iter.collect();
    match argv.first().map(String::as_str) {
        Some("--help" | "-h" | "help") => {
            crate::banner::print_help();
            return Err(ExitCode::SUCCESS);
        }
        Some("banner") => {
            crate::banner::print_banner();
            return Err(ExitCode::SUCCESS);
        }
        _ => {}
    }
    let mut iter = argv.drain(..);
    let mut raw = Raw::new();
    let mut command: Option<String> = None;
    while let Some(arg) = iter.next() {
        parse_flag(&mut raw, arg, &mut command, &mut iter)?;
    }
    let Some(cmd) = command else {
        // Sem comando: banner + erro de uso no stderr, stdout vazio, exit 2 (contrato inalterado).
        eprintln!("{}", crate::banner::BANNER);
        return Err(usage_error("missing command"));
    };
    let mut name = None;
    let mut snapshot_action = None;
    let mut snapshot_path = None;
    let mut rewind_back = None;
    let mut query = String::new();
    let mut eval_code = None;
    let mut plugin_action = None;
    let mut plugin_name = None;
    let mut action = None;
    let mut action_arg = None;
    let mut extra = Vec::new();
    match cmd.as_str() {
        "new" => name = raw.positionals.first().cloned(),
        "snapshot" => {
            snapshot_action = raw.positionals.first().cloned();
            snapshot_path = raw.positionals.get(1).map(PathBuf::from);
        }
        "replay" => raw.replay = raw.positionals.first().map(PathBuf::from),
        "diff" => raw.diff = raw.positionals.iter().map(PathBuf::from).collect(),
        "why" | "docs" | "examples" | "search" => query = raw.positionals.join(" "),
        "eval" => {
            eval_code = if raw.positionals.is_empty() {
                None
            } else {
                Some(raw.positionals.join(" "))
            }
        }
        "rewind" => {
            let Some(arg) = raw.positionals.first() else {
                return Err(usage_error("rewind requires frame count: engine rewind 10"));
            };
            rewind_back = Some(
                arg.parse::<u64>()
                    .map_err(|_| usage_error(&format!("invalid rewind: {arg}")))?,
            );
        }
        "plugin" => {
            plugin_action = raw.positionals.first().cloned();
            plugin_name = raw.positionals.get(1).cloned();
        }
        "telemetry" => {
            action = raw.positionals.first().cloned();
            action_arg = raw.positionals.get(1).cloned();
        }
        "mcp" => {
            action = raw.positionals.first().cloned();
            action_arg = raw.positionals.get(1).cloned();
        }
        "scaffold" => {
            action = raw.positionals.first().cloned();
            action_arg = raw.positionals.get(1).cloned();
        }
        "art" => {
            action = raw.positionals.first().cloned();
            action_arg = raw.positionals.get(1).cloned();
            extra = raw.positionals.iter().skip(2).cloned().collect();
        }
        "edit" => {
            action = raw.positionals.first().cloned();
            action_arg = raw.positionals.get(1).cloned();
        }
        _ => {}
    }
    if raw.record && !raw.out_set {
        raw.out = PathBuf::from("out/inputs.toon");
    }
    if cmd == "filmstrip" && !raw.out_set {
        raw.out = PathBuf::from("out/filmstrip.png");
    }
    if cmd == "record" && !raw.out_set {
        raw.out = PathBuf::from("out/record.gif");
    }
    if cmd == "replay" && raw.replay.is_none() {
        return Err(usage_error("replay requires inputs.toon"));
    }
    if cmd == "new" && name.is_none() {
        return Err(usage_error("new requires project name: engine new my_game"));
    }
    if cmd == "snapshot" && (snapshot_action.is_none() || snapshot_path.is_none()) {
        return Err(usage_error("snapshot requires save|restore and a file"));
    }
    if cmd == "diff" && raw.diff.len() != 2 {
        return Err(usage_error(
            "diff requires two PNGs: engine diff a.png b.png",
        ));
    }
    if cmd == "eval" && eval_code.is_none() {
        return Err(usage_error(
            "eval requires Luau code: engine eval \"return 1+1\"",
        ));
    }
    if cmd == "why" && query.is_empty() {
        return Err(usage_error(
            "why requires a question: engine why invisible player",
        ));
    }
    if cmd == "search" && query.is_empty() {
        return Err(usage_error(
            "search requires a term: engine search \"screen shake\"",
        ));
    }
    if cmd == "net" && raw.net_player >= raw.net_players {
        return Err(usage_error("net requires --player < --players"));
    }
    if cmd == "plugin" && plugin_action.is_none() {
        return Err(usage_error("plugin requires add|rm|list|info"));
    }
    if cmd == "telemetry" && action.is_none() {
        return Err(usage_error("telemetry requires on|off|export"));
    }
    if cmd == "scaffold" && (action.is_none() || action_arg.is_none()) {
        return Err(usage_error(
            "scaffold requires system|entity|controller|scene and a name",
        ));
    }
    if cmd == "edit" && (action.is_none() || action_arg.is_none()) {
        return Err(usage_error(
            "edit requires sprite|vfx|scene and a name: engine edit sprite player",
        ));
    }
    if cmd == "art" && action.as_deref() != Some("todo") {
        return Err(usage_error(
            "art requires action todo: engine art todo [name]",
        ));
    }
    if (raw.size.is_some() || raw.import.is_some()) && cmd != "edit" {
        return Err(usage_error(
            "--size/--import are only valid with engine edit sprite <name>",
        ));
    }
    if raw.resolution.is_some() && cmd != "new" {
        return Err(usage_error(
            "--resolution is only valid with engine new <name>",
        ));
    }
    if (raw.target.is_some() || raw.profile.is_some()) && cmd != "build" {
        return Err(usage_error(
            "--target/--profile are only valid with engine build",
        ));
    }
    if raw.select.is_some() && !raw.overlay {
        return Err(usage_error("--select requires --overlay"));
    }
    let parsed = match cmd.as_str() {
        "run" => cli::Command::Run,
        "state" => cli::Command::State,
        "log" => cli::Command::Log,
        "replay" => cli::Command::Replay,
        "filmstrip" => cli::Command::Filmstrip,
        "ascii" => cli::Command::Ascii,
        "profile" => cli::Command::Profile,
        "bench" => cli::Command::Bench,
        "diff" => cli::Command::Diff,
        "check" => cli::Command::Check,
        "test" => cli::Command::Test,
        "cycle" => cli::Command::Cycle,
        "new" => cli::Command::New,
        "snapshot" => cli::Command::Snapshot,
        "api" => cli::Command::Api,
        "eval" => cli::Command::Eval,
        "dev" => cli::Command::Dev,
        "rewind" => cli::Command::Rewind,
        "playtest" => cli::Command::Playtest,
        "why" => cli::Command::Why,
        "plugin" => cli::Command::Plugin,
        "map" => cli::Command::Map,
        "status" => cli::Command::Status,
        "resume" => cli::Command::Resume,
        "docs" => cli::Command::Docs,
        "examples" => cli::Command::Examples,
        "search" => cli::Command::Search,
        "telemetry" => cli::Command::Telemetry,
        "mcp" => cli::Command::Mcp,
        "live" => cli::Command::Live,
        "assets" => cli::Command::Assets,
        "art" => cli::Command::Art,
        "scaffold" => cli::Command::Scaffold,
        "edit" => cli::Command::Edit,
        "record" => cli::Command::Record,
        "build" => cli::Command::Build,
        "board" => cli::Command::Board,
        "net" => cli::Command::Net,
        "screenshot" => cli::Command::Screenshot,
        other => return Err(usage_error(&format!("unknown command: {other}"))),
    };
    Ok(cli::Cli {
        format: raw.format,
        seed: raw.seed,
        seed_set: raw.seed_set,
        frames: raw.frames,
        frames_set: raw.frames_set,
        frame_list: raw.frame_list,
        frame: raw.frame,
        filter: raw.filter,
        full: raw.full,
        out: raw.out,
        out_set: raw.out_set,
        record: raw.record,
        replay: raw.replay,
        diff: raw.diff,
        overlay: raw.overlay,
        select: raw.select,
        window: raw.window,
        log: raw.log,
        vsync: raw.vsync,
        stats: raw.stats,
        expect: raw.expect,
        name,
        snapshot_action,
        snapshot_path,
        rewind_back,
        query,
        eval_code,
        plugin_action,
        plugin_name,
        timeout_ms: raw.timeout_ms,
        emit: raw.emit,
        budget: raw.budget,
        budget_set: raw.budget_set,
        since: raw.since,
        page: raw.page,
        theme: raw.theme,
        calm: raw.calm,
        action,
        action_arg,
        template: raw.template,
        extra,
        fps: raw.fps,
        scale: raw.scale,
        sound: raw.sound,
        size: raw.size,
        import: raw.import,
        resolution: raw.resolution,
        target: raw.target,
        profile: raw.profile,
        net_player: raw.net_player,
        net_players: raw.net_players,
        net_bind: raw.net_bind,
        net_peers: raw.net_peers,
        net_dht_bootstrap: raw.net_dht_bootstrap,
        net_stun: raw.net_stun,
        net_relay: raw.net_relay,
        net_turn: raw.net_turn,
        net_turn_user: raw.net_turn_auth.as_ref().map(|(u, _)| u.clone()),
        net_turn_pass: raw.net_turn_auth.as_ref().map(|(_, p)| p.clone()),
        net_room: raw.net_room,
        command: parsed,
    })
}

/// `--help`/`-h` em qualquer posição: banner + uso em stdout, exit 0.
pub(crate) fn help_exit() -> ExitCode {
    crate::banner::print_help();
    ExitCode::SUCCESS
}

#[cfg(test)]
#[path = "args_tests.rs"]
mod tests;
