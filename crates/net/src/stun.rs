//! STUN mínimo (RFC 5389): Binding Request/Response e XOR-MAPPED-ADDRESS
//! (ENG-12-09). Não é um servidor TURN; NAT traversal usa o socket do jogo.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

pub const MAGIC_COOKIE: u32 = 0x2112_A442;
pub const BINDING_REQUEST: u16 = 0x0001;
pub const BINDING_SUCCESS: u16 = 0x0101;
pub const ATTR_XOR_MAPPED: u16 = 0x0020;
pub const ATTR_MAPPED: u16 = 0x0001;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StunError {
    Timeout,
    Malformed,
    WrongTransaction,
    ServerError(u16),
    Io(String),
}

impl std::fmt::Display for StunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for StunError {}

pub fn binding_request(txid: &[u8; 12]) -> [u8; 20] {
    let mut out = [0u8; 20];
    out[0..2].copy_from_slice(&BINDING_REQUEST.to_be_bytes());
    out[2..4].copy_from_slice(&0u16.to_be_bytes());
    out[4..8].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
    out[8..20].copy_from_slice(txid);
    out
}

pub fn parse_binding_response(buf: &[u8], txid: &[u8; 12]) -> Result<SocketAddr, StunError> {
    if buf.len() < 20 {
        return Err(StunError::Malformed);
    }
    if &buf[8..20] != txid {
        return Err(StunError::WrongTransaction);
    }
    if u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) != MAGIC_COOKIE {
        return Err(StunError::Malformed);
    }
    let msg_type = u16::from_be_bytes([buf[0], buf[1]]);
    if msg_type == 0x0111 {
        return Err(StunError::ServerError(u16::from_be_bytes([buf[2], buf[3]])));
    }
    if msg_type != BINDING_SUCCESS {
        return Err(StunError::Malformed);
    }
    let len = u16::from_be_bytes([buf[2], buf[3]]) as usize;
    if 20 + len > buf.len() {
        return Err(StunError::Malformed);
    }
    let mut pos = 20usize;
    let end = 20 + len;
    while pos + 4 <= end {
        let attr = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
        let alen = u16::from_be_bytes([buf[pos + 2], buf[pos + 3]]) as usize;
        pos += 4;
        if pos + alen > end {
            return Err(StunError::Malformed);
        }
        let data = &buf[pos..pos + alen];
        match attr {
            ATTR_XOR_MAPPED if alen >= 8 && data[1] == 0x01 => {
                let xport = u16::from_be_bytes([data[2], data[3]]);
                let port = xport ^ ((MAGIC_COOKIE >> 16) as u16);
                let mut ip = [0u8; 4];
                for i in 0..4 {
                    ip[i] = data[4 + i] ^ (MAGIC_COOKIE.to_be_bytes()[i]);
                }
                return Ok(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(ip)), port));
            }
            ATTR_MAPPED if alen >= 8 && data[1] == 0x01 => {
                let port = u16::from_be_bytes([data[2], data[3]]);
                let ip = Ipv4Addr::new(data[4], data[5], data[6], data[7]);
                return Ok(SocketAddr::new(IpAddr::V4(ip), port));
            }
            _ => {}
        }
        pos += (alen + 3) & !3;
    }
    Err(StunError::Malformed)
}

/// Descobre o endereço reflexivo (server-reflexive) usando o próprio socket.
pub fn stun_discover(
    socket: &UdpSocket,
    server: SocketAddr,
    txid: [u8; 12],
    timeout: Duration,
) -> Result<SocketAddr, StunError> {
    socket
        .send_to(&binding_request(&txid), server)
        .map_err(|e| StunError::Io(e.to_string()))?;
    let deadline = Instant::now() + timeout;
    let mut buf = [0u8; 512];
    loop {
        match socket.recv_from(&mut buf) {
            Ok((len, from)) => {
                if from != server {
                    continue;
                }
                match parse_binding_response(&buf[..len], &txid) {
                    Ok(addr) => return Ok(addr),
                    Err(StunError::WrongTransaction) => continue,
                    Err(e) => return Err(e),
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                if Instant::now() >= deadline {
                    return Err(StunError::Timeout);
                }
                std::thread::yield_now();
            }
            Err(e) => return Err(StunError::Io(e.to_string())),
        }
    }
}

/// Resposta de binding de teste/servidor: devolve o endereço observado.
pub fn build_binding_response(txid: &[u8; 12], observed: SocketAddr) -> Vec<u8> {
    let mut out = vec![0u8; 20];
    out[0..2].copy_from_slice(&BINDING_SUCCESS.to_be_bytes());
    out[4..8].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
    out[8..20].copy_from_slice(txid);
    let mut attr = Vec::new();
    match observed.ip() {
        IpAddr::V4(ip) => {
            attr.extend_from_slice(&ATTR_XOR_MAPPED.to_be_bytes());
            attr.extend_from_slice(&8u16.to_be_bytes());
            attr.push(0);
            attr.push(0x01);
            let port = observed.port() ^ ((MAGIC_COOKIE >> 16) as u16);
            attr.extend_from_slice(&port.to_be_bytes());
            let cookie = MAGIC_COOKIE.to_be_bytes();
            let octets = ip.octets();
            for i in 0..4 {
                attr.push(octets[i] ^ cookie[i]);
            }
        }
        IpAddr::V6(Ipv6Addr::LOCALHOST) => return out,
        IpAddr::V6(_) => {
            attr.extend_from_slice(&ATTR_MAPPED.to_be_bytes());
            attr.extend_from_slice(&20u16.to_be_bytes());
            attr.push(0);
            attr.push(0x02);
            attr.extend_from_slice(&observed.port().to_be_bytes());
            // IPv6 não é suportado no parser mínimo; retorna resposta vazia.
            return out;
        }
    }
    out[2..4].copy_from_slice(&(attr.len() as u16).to_be_bytes());
    out.extend_from_slice(&attr);
    out
}
