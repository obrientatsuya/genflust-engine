//! Codec binário determinístico de `NetMessage` (ENG-12-06): bounds-checked,
//! sem panic em pacote hostil; payload máximo e chunk têm limite explícito.

use crate::wire::{
    Handshake, MAX_CHUNK_BYTES, MAX_PAYLOAD, NetMessage, PROTOCOL_VERSION, WireError,
};

impl NetMessage {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        match self {
            Self::Hello(h) => {
                w.u8(1);
                w.u32(h.version);
                w.bytes(&h.room_id);
                w.u8(h.player);
                w.u64(h.seed);
                w.u8(h.players);
                w.u64(h.code_hash);
                w.u64(h.assets_hash);
                w.u8(h.math_backend);
            }
            Self::Welcome {
                coordinator,
                tick,
                token,
            } => {
                w.u8(2);
                w.u8(*coordinator);
                w.u64(*tick);
                w.u32(*token);
            }
            Self::Input { tick, player, data } => {
                w.u8(3);
                w.u64(*tick);
                w.u8(*player);
                w.slice(data);
            }
            Self::Checksum { tick, hash } => {
                w.u8(4);
                w.u64(*tick);
                w.u64(*hash);
            }
            Self::Heartbeat { tick } => {
                w.u8(5);
                w.u64(*tick);
            }
            Self::ResyncRequest { tick } => {
                w.u8(6);
                w.u64(*tick);
            }
            Self::SnapshotChunk {
                snapshot_id,
                seq,
                total,
                tick,
                expected_hash,
                bytes,
            } => {
                w.u8(7);
                w.u32(*snapshot_id);
                w.u16(*seq);
                w.u16(*total);
                w.u64(*tick);
                w.u64(*expected_hash);
                w.slice(bytes);
            }
            Self::SnapshotAck {
                snapshot_id,
                tick,
                hash,
            } => {
                w.u8(8);
                w.u32(*snapshot_id);
                w.u64(*tick);
                w.u64(*hash);
            }
            Self::Takeover {
                from_tick,
                state_hash,
                token,
                coordinator,
                shadow,
            } => {
                w.u8(9);
                w.u64(*from_tick);
                w.u64(*state_hash);
                w.u32(*token);
                w.u8(*coordinator);
                w.u8(*shadow);
            }
            Self::Ping { t1_us } => {
                w.u8(10);
                w.u64(*t1_us);
            }
            Self::Pong {
                t1_us,
                t2_us,
                t3_us,
            } => {
                w.u8(11);
                w.u64(*t1_us);
                w.u64(*t2_us);
                w.u64(*t3_us);
            }
        }
        w.0
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        if bytes.len() > MAX_PAYLOAD {
            return Err(WireError::TooLarge);
        }
        let mut r = Reader { bytes, pos: 0 };
        let tag = r.u8()?;
        let msg = match tag {
            1 => {
                let version = r.u32()?;
                if version != PROTOCOL_VERSION {
                    return Err(WireError::BadVersion(version));
                }
                let mut room_id = [0u8; 32];
                room_id.copy_from_slice(r.take(32)?);
                Self::Hello(Handshake {
                    version,
                    room_id,
                    player: r.u8()?,
                    seed: r.u64()?,
                    players: r.u8()?,
                    code_hash: r.u64()?,
                    assets_hash: r.u64()?,
                    math_backend: r.u8()?,
                })
            }
            2 => Self::Welcome {
                coordinator: r.u8()?,
                tick: r.u64()?,
                token: r.u32()?,
            },
            3 => Self::Input {
                tick: r.u64()?,
                player: r.u8()?,
                data: r.vec()?,
            },
            4 => Self::Checksum {
                tick: r.u64()?,
                hash: r.u64()?,
            },
            5 => Self::Heartbeat { tick: r.u64()? },
            6 => Self::ResyncRequest { tick: r.u64()? },
            7 => {
                let snapshot_id = r.u32()?;
                let seq = r.u16()?;
                let total = r.u16()?;
                if total == 0 || seq >= total {
                    return Err(WireError::Truncated);
                }
                let tick = r.u64()?;
                let expected_hash = r.u64()?;
                let bytes = r.vec()?;
                if bytes.len() > MAX_CHUNK_BYTES {
                    return Err(WireError::TooLarge);
                }
                Self::SnapshotChunk {
                    snapshot_id,
                    seq,
                    total,
                    tick,
                    expected_hash,
                    bytes,
                }
            }
            8 => Self::SnapshotAck {
                snapshot_id: r.u32()?,
                tick: r.u64()?,
                hash: r.u64()?,
            },
            9 => Self::Takeover {
                from_tick: r.u64()?,
                state_hash: r.u64()?,
                token: r.u32()?,
                coordinator: r.u8()?,
                shadow: r.u8()?,
            },
            10 => Self::Ping { t1_us: r.u64()? },
            11 => Self::Pong {
                t1_us: r.u64()?,
                t2_us: r.u64()?,
                t3_us: r.u64()?,
            },
            other => return Err(WireError::BadTag(other)),
        };
        if r.pos != bytes.len() {
            return Err(WireError::Truncated);
        }
        Ok(msg)
    }
}

#[derive(Default)]
struct Writer(Vec<u8>);

impl Writer {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn bytes(&mut self, v: &[u8]) {
        self.0.extend_from_slice(v);
    }
    fn slice(&mut self, v: &[u8]) {
        let len = v.len().min(u16::MAX as usize);
        self.u16(len as u16);
        self.0.extend_from_slice(&v[..len]);
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], WireError> {
        let end = self.pos.checked_add(n).ok_or(WireError::TooLarge)?;
        if end > self.bytes.len() {
            return Err(WireError::Truncated);
        }
        let out = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(out)
    }
    fn u8(&mut self) -> Result<u8, WireError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, WireError> {
        let mut b = [0u8; 2];
        b.copy_from_slice(self.take(2)?);
        Ok(u16::from_le_bytes(b))
    }
    fn u32(&mut self) -> Result<u32, WireError> {
        let mut b = [0u8; 4];
        b.copy_from_slice(self.take(4)?);
        Ok(u32::from_le_bytes(b))
    }
    fn u64(&mut self) -> Result<u64, WireError> {
        let mut b = [0u8; 8];
        b.copy_from_slice(self.take(8)?);
        Ok(u64::from_le_bytes(b))
    }
    fn vec(&mut self) -> Result<Vec<u8>, WireError> {
        let len = self.u16()? as usize;
        Ok(self.take(len)?.to_vec())
    }
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;
