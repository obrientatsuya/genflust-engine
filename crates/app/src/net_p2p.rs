//! Orquestração P2P do runtime (ENG-12-08/09/11): DHT (anúncio/resolução de
//! peers), STUN/hole-punch/relay via ICE full/mesh e transporte UDP/TURN.

use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use api::EngineError;
use net::{IceCredentials, SessionConfig, SessionCore, TurnClient, TurnClientConfig};

use crate::net_adapter::ProjectSim;
use crate::net_runtime::NetRuntime;

#[path = "net_p2p_discover.rs"]
mod discover;
#[path = "net_p2p_ice.rs"]
mod flow;

#[derive(Debug, Clone)]
pub struct P2pConfig {
    pub room: [u8; 32],
    pub bootstrap: Vec<SocketAddr>,
    pub dht_bind: Option<SocketAddr>,
    pub nat: net::NatConfig,
    pub turn: Option<TurnClientConfig>,
    pub ttl: Duration,
    pub discovery_timeout: Duration,
}

impl Default for P2pConfig {
    fn default() -> Self {
        Self {
            room: [0x47; 32],
            bootstrap: Vec::new(),
            dht_bind: None,
            nat: net::NatConfig {
                punch_attempts: 8,
                probe_timeout: Duration::from_millis(1500),
                ..net::NatConfig::default()
            },
            turn: None,
            ttl: Duration::from_secs(60),
            discovery_timeout: Duration::from_secs(4),
        }
    }
}

pub(crate) fn e190(msg: String, fix: &str) -> EngineError {
    EngineError::new("E190", msg, fix)
}

fn txid_for(room: &[u8; 32], player: u8) -> [u8; 12] {
    let mut out = [0u8; 12];
    let mut state = 0xcbf2_9ce4_8422_2325u64;
    for chunk in [b"genflust-txid-v1".as_slice(), room.as_slice(), &[player]] {
        for b in chunk {
            state ^= u64::from(*b);
            state = state.wrapping_mul(0x100_0000_01b3);
        }
    }
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = (state >> ((i % 8) * 8)) as u8;
    }
    out
}

/// Bind completo: TURN opcional, DHT descobre peers, ICE mesh/STUN fura NAT
/// (ou relay/TURN explícito) e então monta a sessão/transporte de jogo.
pub fn bind_p2p(
    addr: SocketAddr,
    config: SessionConfig,
    project: crate::Project,
    p2p: P2pConfig,
) -> Result<NetRuntime, EngineError> {
    if p2p.bootstrap.is_empty() {
        return Err(e190(
            "P2P exige ao menos um --dht-bootstrap".into(),
            "use --dht-bootstrap <addr:port>",
        ));
    }
    let local_id = config.local_id;
    let players = config.players;
    let socket = UdpSocket::bind(addr).map_err(|e| {
        e190(
            format!("não consegui abrir UDP de jogo em {addr}: {e}"),
            "use um --bind livre",
        )
    })?;
    socket
        .set_nonblocking(true)
        .map_err(|e| e190(e.to_string(), "confira o socket UDP"))?;
    let local_addr = socket
        .local_addr()
        .map_err(|e| e190(e.to_string(), "confira o socket UDP"))?;

    // 0. TURN opcional: aloca antes do anúncio DHT para publicar relay_addr.
    let mut turn = match &p2p.turn {
        Some(cfg) => {
            let mut client = TurnClient::new(cfg.clone());
            let relayed = client
                .allocate(&socket, Duration::from_millis(2000))
                .map_err(|e| {
                    e190(
                        format!("TURN allocate falhou: {e}"),
                        "confira --turn/--turn-user/--turn-pass e o servidor TURN",
                    )
                })?;
            Some((client, relayed))
        }
        None => None,
    };
    let relay_advertised = turn.as_ref().map(|(_, relayed)| *relayed);

    // 1. STUN (candidato server-reflexive); sem STUN usa endereço local.
    let advertised = if p2p.nat.stun_servers.is_empty() {
        local_addr
    } else {
        match net::nat::gather_reflexive(&socket, &p2p.nat, txid_for(&p2p.room, local_id)) {
            Ok(Some(addr)) => addr,
            Ok(None) => local_addr,
            Err(e) => {
                return Err(e190(
                    format!("STUN falhou: {e}"),
                    "confira --stun / firewall ou remova --stun para LAN direta",
                ));
            }
        }
    };

    // 2. Credenciais ICE + DHT (anúncio assinado com relay TURN opcional).
    let ice_local = IceCredentials::random().map_err(|e| {
        e190(
            format!("credenciais ICE falharam: {e}"),
            "verifique o gerador aleatorio do SO",
        )
    })?;
    let found = discover::discover(
        &p2p,
        local_id,
        players,
        advertised,
        relay_advertised,
        &ice_local,
    )?;

    // 3. ICE full/mesh/checklist/nominação; fallback relay/TURN explícito.
    let (transport, peers) = flow::establish(
        socket,
        local_id,
        local_addr,
        advertised,
        &ice_local,
        &p2p,
        &found.records,
        turn.take(),
    )?;
    let sim = ProjectSim::try_new(project).map_err(|e| EngineError::new(e.code, e.msg, e.fix))?;
    let session = SessionCore::new(config, sim).map_err(|e| {
        e190(
            format!("sessão P2P inválida: {e}"),
            "confira --player/--players",
        )
    })?;
    Ok(NetRuntime::assemble(
        session,
        transport,
        peers,
        Some(found.dht),
        Some((
            found.own_slot,
            advertised,
            local_id,
            p2p.ttl,
            ice_local.ufrag.clone(),
            ice_local.pwd.clone(),
            relay_advertised,
        )),
    ))
}
