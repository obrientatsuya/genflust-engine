//! Orquestração P2P do runtime (ENG-12-08/09/11): DHT (anúncio/resolução de
//! peers), STUN/hole-punch/relay via ICE-lite e transporte UDP/relay.

use std::collections::BTreeMap;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use api::EngineError;
use net::{
    CandidateKind, DhtNode, IceAgent, IceCredentials, IceRole, NatConfig, NatRoute, SessionConfig,
    SessionCore, UdpTransport, relay_peer_addr,
};

use crate::net_adapter::ProjectSim;
use crate::net_runtime::NetRuntime;

#[derive(Debug, Clone)]
pub struct P2pConfig {
    pub room: [u8; 32],
    pub bootstrap: Vec<SocketAddr>,
    pub dht_bind: Option<SocketAddr>,
    pub nat: NatConfig,
    pub ttl: Duration,
    pub discovery_timeout: Duration,
}

impl Default for P2pConfig {
    fn default() -> Self {
        Self {
            room: [0x47; 32],
            bootstrap: Vec::new(),
            dht_bind: None,
            nat: NatConfig {
                punch_attempts: 8,
                probe_timeout: Duration::from_millis(1500),
                ..NatConfig::default()
            },
            ttl: Duration::from_secs(60),
            discovery_timeout: Duration::from_secs(4),
        }
    }
}

fn e190(msg: String, fix: &str) -> EngineError {
    EngineError::new("E190", msg, fix)
}

fn fnv_bytes(chunks: &[&[u8]]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut state = 0xcbf2_9ce4_8422_2325u64;
    for (i, byte) in out.iter_mut().enumerate() {
        for chunk in chunks {
            for b in *chunk {
                state ^= u64::from(*b);
                state = state.wrapping_mul(0x100_0000_01b3);
            }
            state ^= i as u64;
        }
        *byte = (state >> ((i % 8) * 8)) as u8;
    }
    out
}

/// Deriva a chave de slot DHT de um jogador (evita colisão entre players).
fn slot_room(room: &[u8; 32], player: u8) -> [u8; 32] {
    fnv_bytes(&[b"genflust-slot-v1", room, &[player]])
}

fn fnv_u64(chunks: &[&[u8]]) -> u64 {
    let mut state = 0xcbf2_9ce4_8422_2325u64;
    for chunk in chunks {
        for b in *chunk {
            state ^= u64::from(*b);
            state = state.wrapping_mul(0x100_0000_01b3);
        }
    }
    state
}

fn node_id_for(room: &[u8; 32], player: u8) -> u64 {
    let bytes = fnv_bytes(&[b"genflust-node-v1", room, &[player]]);
    u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ])
}

fn seed_for(room: &[u8; 32], player: u8) -> [u8; 32] {
    fnv_bytes(&[b"genflust-seed-v1", room, &[player]])
}

fn txid_for(room: &[u8; 32], player: u8) -> [u8; 12] {
    let seed = fnv_bytes(&[b"genflust-txid-v1", room, &[player]]);
    let mut out = [0u8; 12];
    out.copy_from_slice(&seed[..12]);
    out
}

/// Bind completo: DHT descobre peers, ICE/STUN fura NAT (ou relay explícito)
/// e só então monta a sessão/transporte de jogo.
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

    // 2. DHT: credenciais ICE + slot assinado; resolve registros dos peers.
    let ice_local = IceCredentials::random().map_err(|e| {
        e190(
            format!("credenciais ICE falharam: {e}"),
            "verifique o gerador aleatorio do SO",
        )
    })?;
    let bind = p2p
        .dht_bind
        .unwrap_or_else(|| "127.0.0.1:0".parse().expect("addr valido"));
    let own_slot = slot_room(&p2p.room, local_id);
    let node_id = node_id_for(&p2p.room, local_id);
    let mut dht = DhtNode::bind_with_seed(
        bind,
        node_id,
        p2p.bootstrap.clone(),
        seed_for(&p2p.room, local_id),
    )
    .map_err(|e| e190(format!("DHT bind falhou: {e}"), "use --dht-bind livre"))?;
    dht.announce_with_ice(
        own_slot,
        advertised,
        local_id,
        p2p.ttl,
        &ice_local.ufrag,
        &ice_local.pwd,
    )
    .map_err(|e| {
        e190(
            format!("DHT announce falhou: {e}"),
            "confira o bootstrap DHT",
        )
    })?;

    let mut found: BTreeMap<u8, net::dht_codec::RoomRecord> = BTreeMap::new();
    let deadline = Instant::now() + p2p.discovery_timeout;
    while found.len() < (players.saturating_sub(1)) as usize && Instant::now() < deadline {
        for peer in 0..players {
            if peer == local_id || found.contains_key(&peer) {
                continue;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let slice = remaining.min(Duration::from_millis(200));
            if let Ok(Some(record)) = dht.resolve_record(slot_room(&p2p.room, peer), slice) {
                found.insert(peer, record);
            }
        }
    }
    if found.len() < (players.saturating_sub(1)) as usize {
        return Err(e190(
            format!(
                "DHT nao encontrou todos os peers ({}/{})",
                found.len(),
                players.saturating_sub(1)
            ),
            "confira --dht-bootstrap, --room/--players e o TTL do anuncio",
        ));
    }

    // 3. ICE/STUN/checklist/MESSAGE-INTEGRITY/relay por peer, mesmo socket.
    let token = u32::from(local_id) + 1;
    let mut routes: BTreeMap<u8, NatRoute> = BTreeMap::new();
    let tie = fnv_u64(&[
        b"genflust-ice-tie",
        &p2p.room,
        &[local_id],
        local_addr.to_string().as_bytes(),
    ]);
    for (peer, record) in &found {
        if record.ice_ufrag.is_empty() || record.ice_pwd.is_empty() {
            return Err(e190(
                format!("peer {peer} anunciou sem credenciais ICE"),
                "atualize o peer/engine para anunciar ufrag/pwd",
            ));
        }
        let role = if local_id < *peer {
            IceRole::Controlling
        } else {
            IceRole::Controlled
        };
        let mut ice = IceAgent::new(role, ice_local.clone(), tie);
        ice.set_remote_credentials(IceCredentials {
            ufrag: record.ice_ufrag.clone(),
            pwd: record.ice_pwd.clone(),
        });
        ice.add_local(CandidateKind::Host, local_addr);
        if advertised != local_addr {
            ice.add_local(CandidateKind::ServerReflexive, advertised);
        }
        let kind = if p2p.nat.stun_servers.is_empty() {
            CandidateKind::Host
        } else {
            CandidateKind::ServerReflexive
        };
        ice.add_remote(kind, record.addr);
        let route = ice.connect(&socket, token, &p2p.nat).map_err(|e| {
            e190(
                format!("NAT/ICE falhou para peer {peer} ({}): {e}", record.addr),
                "use --stun/--relay validos ou mesma LAN/porta acessivel",
            )
        })?;
        routes.insert(*peer, route);
    }

    let use_relay = routes.values().any(|r| matches!(r, NatRoute::Relay(_)));
    let transport = if use_relay {
        let relay = p2p.nat.relay.ok_or_else(|| {
            e190(
                "rota relay sem servidor configurado".into(),
                "use --relay <addr>",
            )
        })?;
        UdpTransport::from_socket_relay(socket, relay, token)
            .map_err(|e| e190(format!("registro relay falhou: {e}"), "confira --relay"))?
    } else {
        UdpTransport::from_socket(socket)
    };
    let mut peers: BTreeMap<u8, SocketAddr> = BTreeMap::new();
    for (peer, route) in routes {
        let addr = match route {
            NatRoute::Direct(addr) => addr,
            NatRoute::Relay(relay) => {
                let _ = relay;
                relay_peer_addr(u32::from(peer) + 1)
            }
        };
        peers.insert(peer, addr);
    }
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
        Some(dht),
        Some((
            own_slot,
            advertised,
            local_id,
            p2p.ttl,
            ice_local.ufrag.clone(),
            ice_local.pwd.clone(),
        )),
    ))
}
