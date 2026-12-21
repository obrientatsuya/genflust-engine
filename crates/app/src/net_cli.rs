//! `engine net` headless (ENG-12-11): host/join manual via UDP direto, com
//! handshake validado e saída TOON orçada. Exige build com feature `net`.

use std::path::Path;

use api::{EngineError, Formatter};
use cli::Cli;

#[cfg(not(feature = "net"))]
pub fn run(_root: &Path, _fmt: &dyn Formatter, _cli: &Cli) -> Result<i32, EngineError> {
    Err(EngineError::new(
        "E195",
        "netcode indisponível neste build (feature net ausente)",
        "recompile a engine com --features net",
    ))
}

#[cfg(feature = "net")]
pub fn run(root: &Path, fmt: &dyn Formatter, cli: &Cli) -> Result<i32, EngineError> {
    use std::net::SocketAddr;
    use std::time::{Duration, Instant};

    use api::Value;

    use crate::{NetRuntime, Project};
    use net::SessionConfig;

    let bind: SocketAddr = cli
        .net_bind
        .as_deref()
        .unwrap_or("127.0.0.1:0")
        .parse()
        .map_err(|_| {
            EngineError::new(
                "E190",
                format!(
                    "endereço de bind inválido: {}",
                    cli.net_bind.as_deref().unwrap_or("")
                ),
                "use --bind 127.0.0.1:PORT",
            )
        })?;
    if cli.net_player >= cli.net_players {
        return Err(EngineError::new(
            "E190",
            "player id precisa ser menor que --players",
            "use --player 0 --players 2 (ids 0..players-1)",
        ));
    }
    let mut peers = Vec::new();
    for spec in &cli.net_peers {
        let Some((id, addr)) = spec.split_once('=') else {
            return Err(EngineError::new(
                "E190",
                format!("--peer inválido: {spec}"),
                "use --peer <id>=<addr:port>",
            ));
        };
        let id: u8 = id.parse().map_err(|_| {
            EngineError::new("E190", format!("--peer id inválido: {id}"), "use 0..15")
        })?;
        if id >= cli.net_players || id == cli.net_player {
            return Err(EngineError::new(
                "E190",
                format!("--peer id fora da partida: {id}"),
                "use outro id entre 0 e --players-1",
            ));
        }
        let addr: SocketAddr = addr.parse().map_err(|_| {
            EngineError::new(
                "E190",
                format!("--peer endereço inválido: {addr}"),
                "use ip:porta",
            )
        })?;
        peers.push((id, addr));
    }
    if peers.is_empty() {
        return Err(EngineError::new(
            "E190",
            "engine net exige ao menos um --peer",
            "use --peer 1=127.0.0.1:40001 (rede direta/manual)",
        ));
    }
    let mut config = SessionConfig::new([0x47; 32], cli.net_player, cli.net_players, cli.seed);
    config.rollback_window = 8;
    config.checksum_interval = 4;
    config.heartbeat_interval = 1;
    config.timeout_ticks = 20;
    let project = Project::build(root, cli.seed)?;
    let mut rt = NetRuntime::bind(bind, config, project)?;
    for (id, addr) in &peers {
        rt.add_peer(*id, *addr)?;
    }
    rt.send_hello()?;
    // Aguarda o Hello de todos os peers (retry reliable no flush a cada tick).
    let deadline = Instant::now() + Duration::from_secs(3);
    while rt.handshaken_peers() < peers.len() {
        rt.poll_incoming()?;
        if Instant::now() >= deadline {
            return Err(EngineError::new(
                "E194",
                format!(
                    "handshake incompleto: {}/{} peers",
                    rt.handshaken_peers(),
                    peers.len()
                ),
                "confira --bind/--peer, firewall e o mesmo seed/protocolo",
            ));
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let frames = if cli.frames_set { cli.frames } else { 30 };
    for _ in 0..frames {
        rt.poll_incoming()?;
        rt.tick()?;
        std::thread::sleep(Duration::from_millis(16));
    }
    let deadline = Instant::now() + Duration::from_millis(120);
    while Instant::now() < deadline {
        rt.poll_incoming()?;
        std::thread::sleep(Duration::from_millis(2));
    }
    let state_hash = rt.project().state_hash()?;
    let table = Value::table(
        vec![
            "player".into(),
            "players".into(),
            "frames".into(),
            "frame_hash".into(),
            "state_hash".into(),
            "rollbacks".into(),
        ],
        vec![vec![
            Value::s(cli.net_player.to_string()),
            Value::s(cli.net_players.to_string()),
            Value::s(frames.to_string()),
            Value::s(format!("{:016x}", rt.project().frame_hash)),
            Value::s(format!("{state_hash:016x}")),
            Value::s(rt.session().rollback_count.to_string()),
        ]],
    );
    print!("{}", fmt.format("net", &table));
    Ok(0)
}
