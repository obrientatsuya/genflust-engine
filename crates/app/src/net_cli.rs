//! `engine net` headless (ENG-12-11): join manual por `--peer` ou descoberta
//! P2P via DHT/STUN/relay (`--dht-bootstrap`), handshake validado e saída TOON.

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

/// `--room`: exige 64 bytes hex ASCII (o slice por byte só é seguro em ASCII).
#[cfg(feature = "net")]
fn room_id(text: &str) -> Result<[u8; 32], EngineError> {
    let bad = |msg: String, fix: &str| EngineError::new("E190", msg, fix);
    if text.len() != 64 || !text.is_ascii() {
        return Err(bad(
            format!("--room precisa de 64 hex (recebeu {}): {text}", text.len()),
            "gere 32 bytes em hex (ex.: 64 caracteres 0-9a-f)",
        ));
    }
    let mut room = [0u8; 32];
    for (i, pair) in text.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let pair = std::str::from_utf8(pair)
            .map_err(|_| bad("--room com hex inválido".into(), "use 0-9a-f"))?;
        room[i] = u8::from_str_radix(pair, 16)
            .map_err(|_| bad("--room com hex inválido".into(), "use 0-9a-f"))?;
    }
    Ok(room)
}

#[cfg(feature = "net")]
pub fn run(root: &Path, fmt: &dyn Formatter, cli: &Cli) -> Result<i32, EngineError> {
    use std::net::SocketAddr;
    use std::time::{Duration, Instant};

    use api::Value;

    use crate::{NetRuntime, P2pConfig, Project, bind_p2p};
    use net::{NatConfig, SessionConfig};

    fn bad(msg: impl Into<String>, fix: &str) -> EngineError {
        EngineError::new("E190", msg.into(), fix)
    }
    fn addr(text: &str, what: &str) -> Result<SocketAddr, EngineError> {
        text.parse()
            .map_err(|_| bad(format!("{what} inválido: {text}"), "use ip:porta"))
    }
    let bind = addr(cli.net_bind.as_deref().unwrap_or("127.0.0.1:0"), "--bind")?;
    if cli.net_player >= cli.net_players {
        return Err(bad(
            "player id precisa ser menor que --players",
            "use --player 0 --players 2 (ids 0..players-1)",
        ));
    }
    let mut manual = Vec::new();
    for spec in &cli.net_peers {
        let Some((id, raw)) = spec.split_once('=') else {
            return Err(bad(
                format!("--peer inválido: {spec}"),
                "use --peer <id>=<addr:port>",
            ));
        };
        let id: u8 = id
            .parse()
            .map_err(|_| bad(format!("--peer id inválido: {id}"), "use 0..15"))?;
        if id >= cli.net_players || id == cli.net_player {
            return Err(bad(
                format!("--peer id fora da partida: {id}"),
                "use outro id",
            ));
        }
        manual.push((id, addr(raw, "--peer endereço")?));
    }
    let mut bootstrap = Vec::new();
    for raw in &cli.net_dht_bootstrap {
        bootstrap.push(addr(raw, "--dht-bootstrap")?);
    }
    let mut stun_servers = Vec::new();
    for raw in &cli.net_stun {
        stun_servers.push(addr(raw, "--stun")?);
    }
    let relay = cli
        .net_relay
        .as_deref()
        .map(|raw| addr(raw, "--relay"))
        .transpose()?;
    let turn_addr = cli
        .net_turn
        .as_deref()
        .map(|raw| addr(raw, "--turn"))
        .transpose()?;
    let turn = match turn_addr {
        Some(server) => {
            let (Some(username), Some(password)) =
                (cli.net_turn_user.clone(), cli.net_turn_pass.clone())
            else {
                return Err(bad(
                    "--turn exige --turn-user e --turn-pass",
                    "use --turn <addr> --turn-user <usuario> --turn-pass <senha>",
                ));
            };
            Some(net::TurnClientConfig {
                server,
                username,
                password,
                lifetime_secs: 600,
            })
        }
        None => {
            if cli.net_turn_user.is_some() || cli.net_turn_pass.is_some() {
                return Err(bad(
                    "--turn-user/--turn-pass exigem --turn",
                    "use --turn <addr> junto com as credenciais",
                ));
            }
            None
        }
    };
    if relay.is_some() && turn.is_some() {
        return Err(bad(
            "--relay (UDP) e --turn (RFC 5766) sao mutuamente exclusivos",
            "use --relay para relay UDP ou --turn para TURN",
        ));
    }
    let room = match &cli.net_room {
        Some(hex) => room_id(hex)?,
        None => [0x47; 32],
    };
    if bootstrap.is_empty() && manual.is_empty() {
        return Err(bad(
            "engine net exige --peer (manual) ou --dht-bootstrap (P2P)",
            "use --peer 1=127.0.0.1:40001 ou --dht-bootstrap 127.0.0.1:6881",
        ));
    }
    if !bootstrap.is_empty() && !manual.is_empty() {
        return Err(bad(
            "--peer manual e --dht-bootstrap não podem ser misturados",
            "use somente um modo de descoberta",
        ));
    }
    let mut config = SessionConfig::new(room, cli.net_player, cli.net_players, cli.seed);
    config.rollback_window = 8;
    config.checksum_interval = 4;
    config.heartbeat_interval = 1;
    config.timeout_ticks = 20;
    let project = Project::build(root, cli.seed)?;
    let mut rt = if bootstrap.is_empty() {
        if !stun_servers.is_empty() || relay.is_some() || turn.is_some() {
            return Err(bad(
                "--stun/--relay/--turn exigem o modo --dht-bootstrap",
                "use --dht-bootstrap para NAT/ICE ou remova-os no modo manual",
            ));
        }
        let mut rt = NetRuntime::bind(bind, config, project)?;
        for (id, peer_addr) in &manual {
            rt.add_peer(*id, *peer_addr)?;
        }
        rt
    } else {
        let nat = NatConfig {
            stun_servers,
            relay,
            punch_attempts: 8,
            probe_timeout: Duration::from_millis(1500),
        };
        let p2p = P2pConfig {
            room,
            bootstrap,
            dht_bind: None,
            nat,
            turn,
            ttl: Duration::from_secs(60),
            discovery_timeout: Duration::from_secs(4),
        };
        bind_p2p(bind, config, project, p2p)?
    };
    rt.send_hello()?;
    let expected_peers = rt.peer_count();
    let deadline = Instant::now() + Duration::from_secs(3);
    while rt.handshaken_peers() < expected_peers {
        rt.poll_incoming()?;
        if Instant::now() >= deadline {
            return Err(EngineError::new(
                "E194",
                format!(
                    "handshake incompleto: {}/{} peers",
                    rt.handshaken_peers(),
                    expected_peers
                ),
                "confira --bind/--peer/--dht-bootstrap, firewall e o mesmo seed/protocolo",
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
    let settle = Instant::now() + Duration::from_millis(120);
    while Instant::now() < settle {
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

#[cfg(all(test, feature = "net"))]
mod tests {
    use super::room_id;

    #[test]
    fn room_rejects_non_ascii_and_bad_hex_without_panic() {
        // 64 bytes com um multibyte em offset impar: o slice [0..2] cairia no meio de é.
        let bad_unicode = format!("aé{}", "b".repeat(61));
        assert_eq!(bad_unicode.len(), 64);
        assert_eq!(room_id(&bad_unicode).unwrap_err().code, "E190");
        assert_eq!(room_id(&"z".repeat(64)).unwrap_err().code, "E190");
        assert_eq!(room_id("abc").unwrap_err().code, "E190");
        assert_eq!(room_id(&"ab".repeat(32)).unwrap().len(), 32);
    }
}
