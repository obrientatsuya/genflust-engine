//! Flag parsing for `engine net` (kept apart to stay within R1 line budget).

use std::process::ExitCode;

use super::{Raw, next_value, usage_error};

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
        _ => return Err(usage_error(&format!("unknown flag: {flag}"))),
    }
    Ok(())
}
