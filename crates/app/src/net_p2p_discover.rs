//! Descoberta DHT do runtime P2P (ENG-12-08/09): anúncio assinado com
//! credenciais ICE + relay TURN opcional e resolução dos slots dos peers.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use api::EngineError;
use net::{DhtNode, IceCredentials};

use super::{P2pConfig, e190};

pub(crate) struct Discovered {
    pub dht: DhtNode,
    pub own_slot: [u8; 32],
    pub records: BTreeMap<u8, net::dht_codec::RoomRecord>,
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

fn slot_room(room: &[u8; 32], player: u8) -> [u8; 32] {
    fnv_bytes(&[b"genflust-slot-v1", room, &[player]])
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

pub(crate) fn discover(
    p2p: &P2pConfig,
    local_id: u8,
    players: u8,
    advertised: SocketAddr,
    relay_advertised: Option<SocketAddr>,
    ice_local: &IceCredentials,
) -> Result<Discovered, EngineError> {
    let bind = p2p
        .dht_bind
        .unwrap_or_else(|| "127.0.0.1:0".parse().expect("addr valido"));
    let own_slot = slot_room(&p2p.room, local_id);
    let mut dht = DhtNode::bind_with_seed(
        bind,
        node_id_for(&p2p.room, local_id),
        p2p.bootstrap.clone(),
        seed_for(&p2p.room, local_id),
    )
    .map_err(|e| e190(format!("DHT bind falhou: {e}"), "use --dht-bind livre"))?;
    dht.announce_full(
        own_slot,
        advertised,
        local_id,
        p2p.ttl,
        &ice_local.ufrag,
        &ice_local.pwd,
        relay_advertised,
    )
    .map_err(|e| {
        e190(
            format!("DHT announce falhou: {e}"),
            "confira o bootstrap DHT",
        )
    })?;

    let mut records: BTreeMap<u8, net::dht_codec::RoomRecord> = BTreeMap::new();
    let deadline = Instant::now() + p2p.discovery_timeout;
    while records.len() < (players.saturating_sub(1)) as usize && Instant::now() < deadline {
        for peer in 0..players {
            if peer == local_id || records.contains_key(&peer) {
                continue;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let slice = remaining.min(Duration::from_millis(200));
            if let Ok(Some(record)) = dht.resolve_record(slot_room(&p2p.room, peer), slice) {
                records.insert(peer, record);
            }
        }
    }
    if records.len() < (players.saturating_sub(1)) as usize {
        return Err(e190(
            format!(
                "DHT nao encontrou todos os peers ({}/{})",
                records.len(),
                players.saturating_sub(1)
            ),
            "confira --dht-bootstrap, --room/--players e o TTL do anuncio",
        ));
    }
    Ok(Discovered {
        dht,
        own_slot,
        records,
    })
}
