//! ICE full/mesh e fallback relay/TURN do runtime P2P (ENG-12-09).

use std::collections::BTreeMap;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use api::EngineError;
use net::dht_codec::RoomRecord;
use net::{
    CandidateKind, IceAgent, IceCredentials, IceRole, NatError, NatRoute, TurnClient, UdpTransport,
    relay_peer_addr,
};

use super::{P2pConfig, e190};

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

fn build_agents(
    local_id: u8,
    local_addr: SocketAddr,
    advertised: SocketAddr,
    ice_local: &IceCredentials,
    p2p: &P2pConfig,
    records: &BTreeMap<u8, RoomRecord>,
) -> Result<BTreeMap<u8, IceAgent>, EngineError> {
    let mut agents = BTreeMap::new();
    for (peer, record) in records {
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
        let tie = fnv_u64(&[b"genflust-ice-tie", &p2p.room, &[local_id, *peer]]);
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
        agents.insert(*peer, ice);
    }
    Ok(agents)
}

fn build_transport(
    socket: UdpSocket,
    routes: BTreeMap<u8, NatRoute>,
    token: u32,
    p2p: &P2pConfig,
) -> Result<(UdpTransport, BTreeMap<u8, SocketAddr>), EngineError> {
    let use_relay = routes.values().any(|r| matches!(r, NatRoute::Relay(_)));
    let transport = if use_relay {
        let relay = p2p.nat.relay.ok_or_else(|| {
            e190(
                "rota relay sem servidor configurado".into(),
                "use --relay <addr> ou --turn <addr>",
            )
        })?;
        UdpTransport::from_socket_relay(socket, relay, token)
            .map_err(|e| e190(format!("registro relay falhou: {e}"), "confira --relay"))?
    } else {
        UdpTransport::from_socket(socket)
    };
    let mut peers = BTreeMap::new();
    for (peer, route) in routes {
        let addr = match route {
            NatRoute::Direct(addr) => addr,
            NatRoute::Relay(_) => relay_peer_addr(u32::from(peer) + 1),
        };
        peers.insert(peer, addr);
    }
    Ok((transport, peers))
}

fn turn_fallback(
    socket: UdpSocket,
    records: &BTreeMap<u8, RoomRecord>,
    turn: (TurnClient, SocketAddr),
) -> Result<(UdpTransport, BTreeMap<u8, SocketAddr>), EngineError> {
    let (mut client, _own_relay) = turn;
    let timeout = Duration::from_millis(1500);
    let mut peers = BTreeMap::new();
    for (peer, record) in records {
        let Some(peer_relay) = record.relay_addr else {
            return Err(e190(
                format!("peer {peer} anunciou sem relay TURN"),
                "use --turn/--turn-user/--turn-pass em todos os peers",
            ));
        };
        client
            .create_permission(&socket, peer_relay, timeout)
            .map_err(|e| e190(format!("TURN permission falhou: {e}"), "confira o TURN"))?;
        client
            .bind_channel(&socket, peer_relay, timeout)
            .map_err(|e| e190(format!("TURN channel falhou: {e}"), "confira o TURN"))?;
        peers.insert(*peer, peer_relay);
    }
    Ok((UdpTransport::from_socket_turn(socket, client), peers))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn establish(
    socket: UdpSocket,
    local_id: u8,
    local_addr: SocketAddr,
    advertised: SocketAddr,
    ice_local: &IceCredentials,
    p2p: &P2pConfig,
    records: &BTreeMap<u8, RoomRecord>,
    turn: Option<(TurnClient, SocketAddr)>,
) -> Result<(UdpTransport, BTreeMap<u8, SocketAddr>), EngineError> {
    let mut agents = build_agents(local_id, local_addr, advertised, ice_local, p2p, records)?;
    let mut nat = p2p.nat.clone();
    if turn.is_some() {
        nat.relay = None;
    }
    let token = u32::from(local_id) + 1;
    match net::connect_mesh(&socket, &mut agents, token, &nat) {
        Ok(routes) => build_transport(socket, routes, token, p2p),
        Err(NatError::NoRoute) if turn.is_some() => {
            let Some(turn) = turn else {
                return Err(e190("TURN ausente no fallback".into(), "confira --turn"));
            };
            turn_fallback(socket, records, turn)
        }
        Err(e) => Err(e190(
            format!("NAT/ICE falhou: {e}"),
            "use --stun/--relay/--turn válidos ou mesma LAN/porta acessível",
        )),
    }
}
