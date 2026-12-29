//! STUN/ICE wire (RFC 5389/8445 subset): Binding request/success/error com
//! USERNAME, PRIORITY, ICE-CONTROLLING/ICE-CONTROLLED, USE-CANDIDATE,
//! XOR-MAPPED-ADDRESS e MESSAGE-INTEGRITY HMAC-SHA1 (short-term credentials).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use hmac::{Hmac, Mac};
use sha1::Sha1;

use crate::stun::{MAGIC_COOKIE, StunError};

type HmacSha1 = Hmac<Sha1>;

pub const BINDING_REQUEST: u16 = 0x0001;
pub const BINDING_SUCCESS: u16 = 0x0101;
pub const BINDING_ERROR: u16 = 0x0111;
pub const ATTR_USERNAME: u16 = 0x0006;
pub const ATTR_MESSAGE_INTEGRITY: u16 = 0x0008;
pub const ATTR_ERROR_CODE: u16 = 0x0009;
pub const ATTR_XOR_MAPPED: u16 = 0x0020;
pub const ATTR_PRIORITY: u16 = 0x0024;
pub const ATTR_USE_CANDIDATE: u16 = 0x0025;
pub const ATTR_ICE_CONTROLLED: u16 = 0x8029;
pub const ATTR_ICE_CONTROLLING: u16 = 0x802a;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IceRoleAttr {
    Controlling(u64),
    Controlled(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IceMessage {
    pub msg_type: u16,
    pub txid: [u8; 12],
    pub username: Option<String>,
    pub priority: Option<u32>,
    pub role: Option<IceRoleAttr>,
    pub use_candidate: bool,
    pub mapped: Option<SocketAddr>,
    pub error_code: Option<u16>,
    pub integrity: bool,
}

fn header(msg_type: u16, txid: &[u8; 12], body_len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(20 + body_len);
    out.extend_from_slice(&msg_type.to_be_bytes());
    out.extend_from_slice(&(body_len as u16).to_be_bytes());
    out.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
    out.extend_from_slice(txid);
    out
}

fn push_attr(out: &mut Vec<u8>, kind: u16, value: &[u8]) {
    out.extend_from_slice(&kind.to_be_bytes());
    out.extend_from_slice(&(value.len() as u16).to_be_bytes());
    out.extend_from_slice(value);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

fn push_xor_mapped(out: &mut Vec<u8>, addr: SocketAddr) {
    match addr.ip() {
        IpAddr::V4(ip) => {
            let mut val = Vec::with_capacity(8);
            val.push(0);
            val.push(1);
            let port = addr.port() ^ ((MAGIC_COOKIE >> 16) as u16);
            val.extend_from_slice(&port.to_be_bytes());
            let cookie = MAGIC_COOKIE.to_be_bytes();
            for (i, b) in ip.octets().iter().enumerate() {
                val.push(b ^ cookie[i]);
            }
            push_attr(out, ATTR_XOR_MAPPED, &val);
        }
        IpAddr::V6(_) => {
            let port = addr.port();
            let mut val = vec![0, 2];
            val.extend_from_slice(&port.to_be_bytes());
            val.extend_from_slice(&[0u8; 16]);
            push_attr(out, ATTR_XOR_MAPPED, &val);
        }
    }
}

fn add_integrity(mut msg: Vec<u8>, key: &[u8]) -> Result<Vec<u8>, StunError> {
    let len = u16::try_from(msg.len() - 20 + 24).map_err(|_| StunError::Malformed)?;
    msg[2..4].copy_from_slice(&len.to_be_bytes());
    let mut mac = HmacSha1::new_from_slice(key).map_err(|_| StunError::Malformed)?;
    mac.update(&msg);
    let tag = mac.finalize().into_bytes();
    push_attr(&mut msg, ATTR_MESSAGE_INTEGRITY, &tag);
    Ok(msg)
}

fn role_attr(out: &mut Vec<u8>, role: Option<IceRoleAttr>) {
    match role {
        Some(IceRoleAttr::Controlling(v)) => push_attr(out, ATTR_ICE_CONTROLLING, &v.to_be_bytes()),
        Some(IceRoleAttr::Controlled(v)) => push_attr(out, ATTR_ICE_CONTROLLED, &v.to_be_bytes()),
        None => {}
    }
}

impl IceMessage {
    pub fn binding_request(
        txid: [u8; 12],
        username: &str,
        priority: u32,
        role: IceRoleAttr,
        use_candidate: bool,
        key: &str,
    ) -> Result<Vec<u8>, StunError> {
        let mut body = Vec::new();
        push_attr(&mut body, ATTR_USERNAME, username.as_bytes());
        push_attr(&mut body, ATTR_PRIORITY, &priority.to_be_bytes());
        role_attr(&mut body, Some(role));
        if use_candidate {
            push_attr(&mut body, ATTR_USE_CANDIDATE, &[]);
        }
        let mut msg = header(BINDING_REQUEST, &txid, body.len());
        msg.extend_from_slice(&body);
        add_integrity(msg, key.as_bytes())
    }

    pub fn binding_success(
        txid: [u8; 12],
        mapped: SocketAddr,
        role: Option<IceRoleAttr>,
        key: &str,
    ) -> Result<Vec<u8>, StunError> {
        let mut body = Vec::new();
        push_xor_mapped(&mut body, mapped);
        role_attr(&mut body, role);
        let mut msg = header(BINDING_SUCCESS, &txid, body.len());
        msg.extend_from_slice(&body);
        add_integrity(msg, key.as_bytes())
    }

    pub fn binding_error(
        txid: [u8; 12],
        code: u16,
        reason: &str,
        key: Option<&str>,
    ) -> Result<Vec<u8>, StunError> {
        let class = (code / 100) as u8;
        let number = (code % 100) as u8;
        let mut val = vec![0u8, 0u8, class, number];
        val.extend_from_slice(reason.as_bytes());
        let mut body = Vec::new();
        push_attr(&mut body, ATTR_ERROR_CODE, &val);
        let mut msg = header(BINDING_ERROR, &txid, body.len());
        msg.extend_from_slice(&body);
        if let Some(key) = key {
            add_integrity(msg, key.as_bytes())
        } else {
            Ok(msg)
        }
    }

    /// Decodifica e valida MESSAGE-INTEGRITY com `key` (senha curta do receptor).
    pub fn decode(buf: &[u8], key: Option<&str>) -> Result<Self, StunError> {
        if buf.len() < 20 {
            return Err(StunError::Malformed);
        }
        let msg_type = u16::from_be_bytes([buf[0], buf[1]]);
        let len = u16::from_be_bytes([buf[2], buf[3]]) as usize;
        if 20 + len > buf.len() {
            return Err(StunError::Malformed);
        }
        if u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) != MAGIC_COOKIE {
            return Err(StunError::Malformed);
        }
        let mut txid = [0u8; 12];
        txid.copy_from_slice(&buf[8..20]);
        let end = 20 + len;
        let mut pos = 20usize;
        let mut msg = Self {
            msg_type,
            txid,
            username: None,
            priority: None,
            role: None,
            use_candidate: false,
            mapped: None,
            error_code: None,
            integrity: false,
        };
        let mut integrity_seen = false;
        while pos + 4 <= end {
            let kind = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
            let alen = u16::from_be_bytes([buf[pos + 2], buf[pos + 3]]) as usize;
            let start = pos + 4;
            let finish = start + alen;
            if finish > end {
                return Err(StunError::Malformed);
            }
            let data = &buf[start..finish];
            match kind {
                ATTR_USERNAME => {
                    msg.username = Some(
                        std::str::from_utf8(data)
                            .map_err(|_| StunError::Malformed)?
                            .to_string(),
                    );
                }
                ATTR_PRIORITY if alen == 4 => {
                    msg.priority = Some(u32::from_be_bytes([data[0], data[1], data[2], data[3]]));
                }
                ATTR_USE_CANDIDATE if alen == 0 => msg.use_candidate = true,
                ATTR_ICE_CONTROLLING if alen == 8 => {
                    let mut b = [0u8; 8];
                    b.copy_from_slice(data);
                    msg.role = Some(IceRoleAttr::Controlling(u64::from_be_bytes(b)));
                }
                ATTR_ICE_CONTROLLED if alen == 8 => {
                    let mut b = [0u8; 8];
                    b.copy_from_slice(data);
                    msg.role = Some(IceRoleAttr::Controlled(u64::from_be_bytes(b)));
                }
                ATTR_XOR_MAPPED if alen >= 8 => msg.mapped = Some(parse_xor(data)?),
                ATTR_ERROR_CODE if alen >= 4 => {
                    msg.error_code = Some(u16::from(data[2]) * 100 + u16::from(data[3]));
                }
                ATTR_MESSAGE_INTEGRITY => {
                    if alen != 20 {
                        return Err(StunError::Malformed);
                    }
                    if let Some(key) = key {
                        let mut signed = buf[..pos].to_vec();
                        let adjusted =
                            u16::try_from(pos - 20 + 24).map_err(|_| StunError::Malformed)?;
                        signed[2..4].copy_from_slice(&adjusted.to_be_bytes());
                        let mut mac = HmacSha1::new_from_slice(key.as_bytes())
                            .map_err(|_| StunError::Malformed)?;
                        mac.update(&signed);
                        mac.verify_slice(data).map_err(|_| StunError::Malformed)?;
                    } else {
                        return Err(StunError::Malformed);
                    }
                    msg.integrity = true;
                    integrity_seen = true;
                }
                _ => {}
            }
            pos = finish;
            while !pos.is_multiple_of(4) {
                pos += 1;
            }
        }
        if !integrity_seen {
            return Err(StunError::Malformed);
        }
        Ok(msg)
    }
}

fn parse_xor(data: &[u8]) -> Result<SocketAddr, StunError> {
    if data.len() < 8 || data[1] != 1 {
        return Err(StunError::Malformed);
    }
    let xport = u16::from_be_bytes([data[2], data[3]]);
    let port = xport ^ ((MAGIC_COOKIE >> 16) as u16);
    let cookie = MAGIC_COOKIE.to_be_bytes();
    let mut ip = [0u8; 4];
    for i in 0..4 {
        ip[i] = data[4 + i] ^ cookie[i];
    }
    Ok(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(ip)), port))
}
