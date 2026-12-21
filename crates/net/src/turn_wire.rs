//! STUN/TURN wire (RFC 5389/5766 subset): Allocate, Refresh, CreatePermission,
//! ChannelBind, Send/Data Indication, ChannelData, long-term auth (MD5 key +
//! MESSAGE-INTEGRITY HMAC-SHA1), REALM/NONCE e XOR-*-ADDRESS.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use hmac::{Hmac, Mac};
use md5::{Digest, Md5};
use sha1::Sha1;

type HmacSha1 = Hmac<Sha1>;

pub const MAGIC_COOKIE: u32 = 0x2112_A442;
pub const ALLOCATE_REQUEST: u16 = 0x0003;
pub const ALLOCATE_SUCCESS: u16 = 0x0103;
pub const ALLOCATE_ERROR: u16 = 0x0113;
pub const REFRESH_REQUEST: u16 = 0x0004;
pub const REFRESH_SUCCESS: u16 = 0x0104;
pub const REFRESH_ERROR: u16 = 0x0114;
pub const CREATE_PERMISSION_REQUEST: u16 = 0x0008;
pub const CREATE_PERMISSION_SUCCESS: u16 = 0x0108;
pub const CREATE_PERMISSION_ERROR: u16 = 0x0118;
pub const CHANNEL_BIND_REQUEST: u16 = 0x0009;
pub const CHANNEL_BIND_SUCCESS: u16 = 0x0109;
pub const CHANNEL_BIND_ERROR: u16 = 0x0119;
pub const SEND_INDICATION: u16 = 0x0016;
pub const DATA_INDICATION: u16 = 0x0017;
pub const CHANNEL_DATA_BASE: u16 = 0x4000;

pub const ATTR_USERNAME: u16 = 0x0006;
pub const ATTR_MESSAGE_INTEGRITY: u16 = 0x0008;
pub const ATTR_ERROR_CODE: u16 = 0x0009;
pub const ATTR_CHANNEL_NUMBER: u16 = 0x000c;
pub const ATTR_LIFETIME: u16 = 0x000d;
pub const ATTR_XOR_PEER: u16 = 0x0012;
pub const ATTR_DATA: u16 = 0x0013;
pub const ATTR_REALM: u16 = 0x0014;
pub const ATTR_NONCE: u16 = 0x0015;
pub const ATTR_XOR_RELAYED: u16 = 0x0016;
pub const ATTR_REQUESTED_TRANSPORT: u16 = 0x0019;
pub const ATTR_XOR_MAPPED: u16 = 0x0020;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnError {
    Malformed,
    Unauthorized,
    Timeout,
    Protocol(String),
    Io(String),
}

impl std::fmt::Display for TurnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for TurnError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnMessage {
    pub msg_type: u16,
    pub txid: [u8; 12],
    pub attrs: Vec<(u16, Vec<u8>)>,
    pub integrity: bool,
}

fn push_attr(out: &mut Vec<u8>, kind: u16, value: &[u8]) {
    out.extend_from_slice(&kind.to_be_bytes());
    out.extend_from_slice(&(value.len() as u16).to_be_bytes());
    out.extend_from_slice(value);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

pub fn long_term_key(username: &str, realm: &str, password: &str) -> [u8; 16] {
    let mut hash = Md5::new();
    hash.update(format!("{username}:{realm}:{password}").as_bytes());
    let out = hash.finalize();
    let mut key = [0u8; 16];
    key.copy_from_slice(&out);
    key
}

impl TurnMessage {
    pub fn encode(
        msg_type: u16,
        txid: [u8; 12],
        attrs: &[(u16, Vec<u8>)],
        key: Option<&[u8]>,
    ) -> Vec<u8> {
        let mut body = Vec::new();
        for (kind, value) in attrs {
            push_attr(&mut body, *kind, value);
        }
        let mut msg = Vec::with_capacity(20 + body.len() + 24);
        msg.extend_from_slice(&msg_type.to_be_bytes());
        msg.extend_from_slice(&(body.len() as u16).to_be_bytes());
        msg.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
        msg.extend_from_slice(&txid);
        msg.extend_from_slice(&body);
        if let Some(key) = key {
            let adjusted = (msg.len() - 20 + 24) as u16;
            msg[2..4].copy_from_slice(&adjusted.to_be_bytes());
            let mut mac = HmacSha1::new_from_slice(key).expect("hmac aceita qualquer chave");
            mac.update(&msg);
            let tag = mac.finalize().into_bytes();
            push_attr(&mut msg, ATTR_MESSAGE_INTEGRITY, &tag);
        }
        msg
    }

    pub fn decode(buf: &[u8], key: Option<&[u8]>) -> Result<Self, TurnError> {
        if buf.len() < 20 {
            return Err(TurnError::Malformed);
        }
        let msg_type = u16::from_be_bytes([buf[0], buf[1]]);
        let len = u16::from_be_bytes([buf[2], buf[3]]) as usize;
        if 20 + len > buf.len()
            || u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) != MAGIC_COOKIE
        {
            return Err(TurnError::Malformed);
        }
        let mut txid = [0u8; 12];
        txid.copy_from_slice(&buf[8..20]);
        let end = 20 + len;
        let mut pos = 20usize;
        let mut attrs = Vec::new();
        let mut integrity = false;
        while pos + 4 <= end {
            let kind = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
            let alen = u16::from_be_bytes([buf[pos + 2], buf[pos + 3]]) as usize;
            let start = pos + 4;
            let finish = start + alen;
            if finish > end {
                return Err(TurnError::Malformed);
            }
            let data = &buf[start..finish];
            if kind == ATTR_MESSAGE_INTEGRITY {
                if alen != 20 {
                    return Err(TurnError::Malformed);
                }
                integrity = true;
                if let Some(key) = key {
                    let mut signed = buf[..pos].to_vec();
                    let adjusted = (pos - 20 + 24) as u16;
                    signed[2..4].copy_from_slice(&adjusted.to_be_bytes());
                    let mut mac =
                        HmacSha1::new_from_slice(key).map_err(|_| TurnError::Malformed)?;
                    mac.update(&signed);
                    mac.verify_slice(data)
                        .map_err(|_| TurnError::Unauthorized)?;
                }
            }
            attrs.push((kind, data.to_vec()));
            pos = finish;
            while !pos.is_multiple_of(4) {
                pos += 1;
            }
        }
        if key.is_some() && !integrity {
            return Err(TurnError::Unauthorized);
        }
        Ok(Self {
            msg_type,
            txid,
            attrs,
            integrity,
        })
    }

    pub fn get(&self, kind: u16) -> Option<&[u8]> {
        self.attrs
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, v)| v.as_slice())
    }

    pub fn get_str(&self, kind: u16) -> Option<String> {
        self.get(kind)
            .and_then(|v| std::str::from_utf8(v).ok())
            .map(str::to_string)
    }

    pub fn get_u32(&self, kind: u16) -> Option<u32> {
        let v = self.get(kind)?;
        (v.len() == 4).then(|| u32::from_be_bytes([v[0], v[1], v[2], v[3]]))
    }

    pub fn error_code(&self) -> Option<u16> {
        let v = self.get(ATTR_ERROR_CODE)?;
        if v.len() < 4 {
            return None;
        }
        Some(u16::from(v[2]) * 100 + u16::from(v[3]))
    }

    pub fn get_xor_addr(&self, kind: u16) -> Option<SocketAddr> {
        parse_xor(self.get(kind)?).ok()
    }
}

pub fn attr_username(v: &str) -> (u16, Vec<u8>) {
    (ATTR_USERNAME, v.as_bytes().to_vec())
}
pub fn attr_realm(v: &str) -> (u16, Vec<u8>) {
    (ATTR_REALM, v.as_bytes().to_vec())
}
pub fn attr_nonce(v: &str) -> (u16, Vec<u8>) {
    (ATTR_NONCE, v.as_bytes().to_vec())
}
pub fn attr_lifetime(v: u32) -> (u16, Vec<u8>) {
    (ATTR_LIFETIME, v.to_be_bytes().to_vec())
}
pub fn attr_requested_transport_udp() -> (u16, Vec<u8>) {
    (ATTR_REQUESTED_TRANSPORT, vec![17, 0, 0, 0])
}
pub fn attr_channel_number(v: u16) -> (u16, Vec<u8>) {
    (ATTR_CHANNEL_NUMBER, vec![(v >> 8) as u8, v as u8, 0, 0])
}
pub fn attr_error(code: u16, reason: &str) -> (u16, Vec<u8>) {
    let mut v = vec![0, 0, (code / 100) as u8, (code % 100) as u8];
    v.extend_from_slice(reason.as_bytes());
    (ATTR_ERROR_CODE, v)
}
pub fn attr_data(v: &[u8]) -> (u16, Vec<u8>) {
    (ATTR_DATA, v.to_vec())
}

pub fn xor_addr_attr(kind: u16, addr: SocketAddr) -> (u16, Vec<u8>) {
    match addr.ip() {
        IpAddr::V4(ip) => {
            let mut v = Vec::with_capacity(8);
            v.push(0);
            v.push(1);
            let port = addr.port() ^ ((MAGIC_COOKIE >> 16) as u16);
            v.extend_from_slice(&port.to_be_bytes());
            let cookie = MAGIC_COOKIE.to_be_bytes();
            for (i, b) in ip.octets().iter().enumerate() {
                v.push(b ^ cookie[i]);
            }
            (kind, v)
        }
        IpAddr::V6(_) => (
            kind,
            vec![0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ),
    }
}

pub fn parse_xor(data: &[u8]) -> Result<SocketAddr, TurnError> {
    if data.len() < 8 || data[1] != 1 {
        return Err(TurnError::Malformed);
    }
    let port = u16::from_be_bytes([data[2], data[3]]) ^ ((MAGIC_COOKIE >> 16) as u16);
    let cookie = MAGIC_COOKIE.to_be_bytes();
    let mut ip = [0u8; 4];
    for i in 0..4 {
        ip[i] = data[4 + i] ^ cookie[i];
    }
    Ok(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(ip)), port))
}

pub fn encode_channel_data(channel: u16, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + data.len());
    out.extend_from_slice(&channel.to_be_bytes());
    out.extend_from_slice(&(data.len() as u16).to_be_bytes());
    out.extend_from_slice(data);
    out
}

pub fn parse_channel_data(buf: &[u8]) -> Result<(u16, Vec<u8>), TurnError> {
    if buf.len() < 4 {
        return Err(TurnError::Malformed);
    }
    let channel = u16::from_be_bytes([buf[0], buf[1]]);
    let len = u16::from_be_bytes([buf[2], buf[3]]) as usize;
    if !(CHANNEL_DATA_BASE..=0x7fff).contains(&channel) || 4 + len > buf.len() {
        return Err(TurnError::Malformed);
    }
    Ok((channel, buf[4..4 + len].to_vec()))
}

pub fn txid_from_counter(counter: u64) -> [u8; 12] {
    let mut txid = [0u8; 12];
    let mut state = counter ^ 0x9e37_79b9_7f4a_7c15;
    for chunk in txid.chunks_mut(4) {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        chunk.copy_from_slice(&(state as u32).to_be_bytes());
    }
    txid
}
