//! Codec binário do DHT (ENG-12-08): bounds-checked, sem panic em pacote hostil.

use std::net::SocketAddr;

use crate::dht_base::{Reader, put_addr, take_addr};

pub const DHT_MAGIC: &[u8; 4] = b"GND1";
pub const MAX_DHT_PACKET: usize = 1200;
pub const K_BUCKET: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomRecord {
    pub addr: SocketAddr,
    pub player: u8,
    pub ttl_ms: u32,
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
