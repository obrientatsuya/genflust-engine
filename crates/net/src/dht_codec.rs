//! Codec binário do DHT (ENG-12-08): bounds-checked, sem panic em pacote hostil.

use std::net::SocketAddr;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

use crate::dht_base::{Reader, put_addr, put_opt_addr, put_short_str, take_addr};

pub const DHT_MAGIC: &[u8; 4] = b"GND1";
pub const MAX_DHT_PACKET: usize = 1200;
pub const K_BUCKET: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomRecord {
    pub addr: SocketAddr,
    pub player: u8,
    pub ttl_ms: u32,
    pub public_key: [u8; 32],
    pub signature: [u8; 64],
    pub ice_ufrag: String,
    pub ice_pwd: String,
    pub relay_addr: Option<SocketAddr>,
}

const RECORD_DOMAIN: &[u8] = b"genflust-dht-record-v1";

fn record_bytes(room: &[u8; 32], record: &RoomRecord) -> Vec<u8> {
    let mut out = Vec::with_capacity(140);
    out.extend_from_slice(RECORD_DOMAIN);
    out.extend_from_slice(room);
    put_addr(&mut out, record.addr);
    out.push(record.player);
    out.extend_from_slice(&record.ttl_ms.to_le_bytes());
    out.extend_from_slice(&record.public_key);
    put_short_str(&mut out, &record.ice_ufrag);
    put_short_str(&mut out, &record.ice_pwd);
    match record.relay_addr {
        Some(addr) => {
            out.push(1);
            put_addr(&mut out, addr);
        }
        None => out.push(0),
    }
    out
}

/// Assina um registro de sala com a chave Ed25519 derivada de `seed`.
pub fn sign_record(
    seed: [u8; 32],
    room: [u8; 32],
    addr: SocketAddr,
    player: u8,
    ttl_ms: u32,
) -> RoomRecord {
    sign_record_full(seed, room, addr, player, ttl_ms, "", "", None)
}

/// Assina registro incluindo credenciais ICE (ufrag/pwd, curtas).
pub fn sign_record_with_ice(
    seed: [u8; 32],
    room: [u8; 32],
    addr: SocketAddr,
    player: u8,
    ttl_ms: u32,
    ice_ufrag: &str,
    ice_pwd: &str,
) -> RoomRecord {
    sign_record_full(seed, room, addr, player, ttl_ms, ice_ufrag, ice_pwd, None)
}

/// Assina registro completo: credenciais ICE e endere?o relay TURN opcional.
#[allow(clippy::too_many_arguments)]
pub fn sign_record_full(
    seed: [u8; 32],
    room: [u8; 32],
    addr: SocketAddr,
    player: u8,
    ttl_ms: u32,
    ice_ufrag: &str,
    ice_pwd: &str,
    relay_addr: Option<SocketAddr>,
) -> RoomRecord {
    let signing = SigningKey::from_bytes(&seed);
    let public_key = signing.verifying_key().to_bytes();
    let mut record = RoomRecord {
        addr,
        player,
        ttl_ms,
        public_key,
        signature: [0u8; 64],
        ice_ufrag: ice_ufrag.chars().take(64).collect(),
        ice_pwd: ice_pwd.chars().take(64).collect(),
        relay_addr,
    };
    let msg = record_bytes(&room, &record);
    record.signature = signing.sign(&msg).to_bytes();
    record
}

impl RoomRecord {
    /// Verifica assinatura Ed25519 do registro vinculada ? sala.
    pub fn verify(&self, room: &[u8; 32]) -> bool {
        if self.ttl_ms == 0 {
            return false;
        }
        let Ok(verifying) = VerifyingKey::from_bytes(&self.public_key) else {
            return false;
        };
        let sig = Signature::from_bytes(&self.signature);
        verifying
            .verify_strict(&record_bytes(room, self), &sig)
            .is_ok()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DhtMessage {
    Ping {
        id: u64,
    },
    Pong {
        id: u64,
    },
    Store {
        id: u64,
        room: [u8; 32],
        record: RoomRecord,
    },
    FindValue {
        id: u64,
        room: [u8; 32],
    },
    Value {
        id: u64,
        room: [u8; 32],
        record: Option<RoomRecord>,
    },
    Revoke {
        id: u64,
        room: [u8; 32],
    },
    FindNode {
        id: u64,
        target: u64,
    },
    Nodes {
        id: u64,
        target: u64,
        peers: Vec<(u64, SocketAddr)>,
    },
}

impl DhtMessage {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(DHT_MAGIC);
        match self {
            Self::Ping { id } => {
                out.push(0);
                out.extend_from_slice(&id.to_le_bytes());
            }
            Self::Pong { id } => {
                out.push(1);
                out.extend_from_slice(&id.to_le_bytes());
            }
            Self::Store { id, room, record } => {
                out.push(2);
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(room);
                put_addr(&mut out, record.addr);
                out.push(record.player);
                out.extend_from_slice(&record.ttl_ms.to_le_bytes());
                out.extend_from_slice(&record.public_key);
                out.extend_from_slice(&record.signature);
                put_short_str(&mut out, &record.ice_ufrag);
                put_short_str(&mut out, &record.ice_pwd);
                put_opt_addr(&mut out, record.relay_addr);
            }
            Self::FindValue { id, room } => {
                out.push(3);
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(room);
            }
            Self::Value { id, room, record } => {
                out.push(4);
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(room);
                match record {
                    Some(rec) => {
                        out.push(1);
                        put_addr(&mut out, rec.addr);
                        out.push(rec.player);
                        out.extend_from_slice(&rec.ttl_ms.to_le_bytes());
                        out.extend_from_slice(&rec.public_key);
                        out.extend_from_slice(&rec.signature);
                        put_short_str(&mut out, &rec.ice_ufrag);
                        put_short_str(&mut out, &rec.ice_pwd);
                        put_opt_addr(&mut out, rec.relay_addr);
                    }
                    None => out.push(0),
                }
            }
            Self::Revoke { id, room } => {
                out.push(5);
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(room);
            }
            Self::FindNode { id, target } => {
                out.push(6);
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(&target.to_le_bytes());
            }
            Self::Nodes { id, target, peers } => {
                out.push(7);
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(&target.to_le_bytes());
                out.push(peers.len().min(K_BUCKET) as u8);
                for (peer_id, addr) in peers.iter().take(K_BUCKET) {
                    out.extend_from_slice(&peer_id.to_le_bytes());
                    put_addr(&mut out, *addr);
                }
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() > MAX_DHT_PACKET || bytes.len() < 5 || &bytes[..4] != DHT_MAGIC {
            return Err("magic/size");
        }
        let mut r = Reader { bytes, pos: 4 };
        let tag = r.u8()?;
        let id = r.u64()?;
        let msg = match tag {
            0 => Self::Ping { id },
            1 => Self::Pong { id },
            2 => Self::Store {
                id,
                room: r.room()?,
                record: r.record()?,
            },
            3 => Self::FindValue {
                id,
                room: r.room()?,
            },
            4 => {
                let room = r.room()?;
                let found = r.u8()?;
                let record = if found == 1 {
                    Some(r.record()?)
                } else if found == 0 {
                    None
                } else {
                    return Err("found flag");
                };
                Self::Value { id, room, record }
            }
            5 => Self::Revoke {
                id,
                room: r.room()?,
            },
            6 => Self::FindNode {
                id,
                target: r.u64()?,
            },
            7 => {
                let target = r.u64()?;
                let count = r.u8()? as usize;
                if count > K_BUCKET {
                    return Err("peers count");
                }
                let mut peers = Vec::with_capacity(count);
                for _ in 0..count {
                    peers.push((r.u64()?, take_addr(&mut r)?));
                }
                Self::Nodes { id, target, peers }
            }
            _ => return Err("tag"),
        };
        if r.pos != bytes.len() {
            return Err("trailing bytes");
        }
        Ok(msg)
    }
}
