//! Flag parsing for `engine net` (kept apart to stay within R1 line budget).

use std::process::ExitCode;

use super::{Raw, usage_error};

pub(super) fn parse_frame_list(value: &str) -> Result<Vec<u64>, String> {
    let mut frames = Vec::new();
    for part in value.split(',') {
        let frame = part
            .trim()
            .parse::<u64>()
            .map_err(|_| format!("invalid frame: {part}"))?;
        frames.push(frame);
    }
    if frames.is_empty() {
        return Err("empty frame list".to_string());
    }
    Ok(frames)
}

pub(super) fn parse(
    raw: &mut Raw,
    flag: &str,
    args: &mut impl Iterator<Item = String>,
) -> Result<(), ExitCode> {
    match flag {
        "--player" => {
            let v = next_value(args, "--player", "player id 0..15")?;
            raw.net_player = v
                .parse::<u8>()
                .ok()
                .filter(|n| *n < 16)
                .ok_or_else(|| usage_error(&format!("invalid --player: {v}")))?;
        }
        "--players" => {
            let v = next_value(args, "--players", "player count 1..16")?;
            raw.net_players = v
                .parse::<u8>()
                .ok()
                .filter(|n| (1..=16).contains(n))
                .ok_or_else(|| usage_error(&format!("invalid --players: {v}")))?;
        }
        "--bind" => raw.net_bind = Some(next_value(args, "--bind", "addr:port")?),
        "--peer" => raw
            .net_peers
            .push(next_value(args, "--peer", "<id>=<addr:port>")?),
        "--dht-bootstrap" => {
            raw.net_dht_bootstrap
                .push(next_value(args, "--dht-bootstrap", "addr:port")?)
        }
        "--stun" => raw.net_stun.push(next_value(args, "--stun", "addr:port")?),
        "--relay" => raw.net_relay = Some(next_value(args, "--relay", "addr:port")?),
        "--turn" => raw.net_turn = Some(next_value(args, "--turn", "addr:port")?),
        "--turn-user" => {
            let v = next_value(args, "--turn-user", "usuario")?;
            raw.net_turn_auth
                .get_or_insert_with(|| (String::new(), String::new()))
                .0 = v;
        }
        "--turn-pass" => {
            let v = next_value(args, "--turn-pass", "senha")?;
            raw.net_turn_auth
                .get_or_insert_with(|| (String::new(), String::new()))
                .1 = v;
        }
        "--room" => raw.net_room = Some(next_value(args, "--room", "hex de 64 caracteres")?),
        _ => return Err(usage_error(&format!("unknown flag: {flag}"))),
    }
    Ok(())
}

pub(super) fn next_value(
    args: &mut impl Iterator<Item = String>,
    flag: &str,
    what: &str,
) -> Result<String, ExitCode> {
    args.next()
        .ok_or_else(|| usage_error(&format!("{flag} requires {what}")))
}
