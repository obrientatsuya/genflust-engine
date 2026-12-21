//! NAT traversal (ENG-12-09): candidatos, hole punching com token e relay
//! fallback explícito. O socket do jogo é o mesmo do transporte UDP.

use std::collections::BTreeMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::stun::{StunError, stun_discover};

pub const PUNCH_MAGIC: &[u8; 7] = b"GNPUNCH";
pub const PONG_MAGIC: &[u8; 7] = b"GNPONG!";
pub const RELAY_REG: &[u8; 7] = b"GNREG!!";
pub const RELAY_DATA: &[u8; 7] = b"GNRLY!!";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NatError {
    NoRoute,
    Stun(StunError),
    Io(String),
}

impl std::fmt::Display for NatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for NatError {}

#[derive(Debug, Clone)]
pub struct NatConfig {
    pub stun_servers: Vec<SocketAddr>,
    pub relay: Option<SocketAddr>,
    pub punch_attempts: u32,
    pub probe_timeout: Duration,
}

impl Default for NatConfig {
    fn default() -> Self {
        Self {
            stun_servers: Vec::new(),
            relay: None,
            punch_attempts: 3,
            probe_timeout: Duration::from_millis(100),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NatRoute {
    Direct(SocketAddr),
    Relay(SocketAddr),
}

/// Consulta STUN configurado e devolve o candidato reflexivo; lista vazia de
/// servidores = apenas candidatos locais (sem fallback silencioso).
pub fn gather_reflexive(
    socket: &UdpSocket,
    config: &NatConfig,
    txid: [u8; 12],
) -> Result<Option<SocketAddr>, NatError> {
    let mut last = None;
    for server in &config.stun_servers {
        match stun_discover(socket, *server, txid, config.probe_timeout) {
            Ok(addr) => return Ok(Some(addr)),
            Err(e) => last = Some(e),
        }
    }
    match last {
        Some(e) => Err(NatError::Stun(e)),
        None => Ok(None),
    }
}

/// Tenta hole punching simultâneo nos candidatos. Se falhar e houver relay,
/// registra o token no relay e devolve rota explícita; sem relay = `NoRoute`.
pub fn punch_or_relay(
    socket: &UdpSocket,
    candidates: &[SocketAddr],
    token: u32,
    config: &NatConfig,
) -> Result<NatRoute, NatError> {
    let mut probe = Vec::from(&PUNCH_MAGIC[..]);
    probe.extend_from_slice(&token.to_le_bytes());
    for candidate in candidates {
        for _ in 0..config.punch_attempts {
            let _ = socket.send_to(&probe, candidate);
        }
    }
    let mut buf = [0u8; 256];
    let deadline = Instant::now() + config.probe_timeout;
    while Instant::now() < deadline {
        match socket.recv_from(&mut buf) {
            Ok((len, from)) => {
                if len >= 11 && &buf[..7] == PONG_MAGIC && buf[7..11] == token.to_le_bytes() {
                    return Ok(NatRoute::Direct(from));
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                std::thread::yield_now();
            }
            Err(e) => return Err(NatError::Io(e.to_string())),
        }
    }
    let Some(relay) = config.relay else {
        return Err(NatError::NoRoute);
    };
    let mut reg = Vec::from(&RELAY_REG[..]);
    reg.extend_from_slice(&token.to_le_bytes());
    socket
        .send_to(&reg, relay)
        .map_err(|e| NatError::Io(e.to_string()))?;
    Ok(NatRoute::Relay(relay))
}

/// Responde probes de hole punching recebidos (chamado no loop do host).
pub fn answer_punch(socket: &UdpSocket, from: SocketAddr, payload: &[u8]) -> io::Result<bool> {
    if payload.len() == 11 && payload[..7] == PUNCH_MAGIC[..] {
        let mut pong = Vec::from(&PONG_MAGIC[..]);
        pong.extend_from_slice(&payload[7..11]);
        socket.send_to(&pong, from)?;
        return Ok(true);
    }
    Ok(false)
}

/// Relay UDP mínimo (fallback): registra `token -> addr` e encaminha
/// `[RELAY_DATA][dest_token:u32][payload]` para o destino registrado.
pub struct RelayServer {
    socket: UdpSocket,
    routes: BTreeMap<u32, SocketAddr>,
}

impl RelayServer {
    pub fn bind(addr: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            routes: BTreeMap::new(),
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub fn poll_once(&mut self) -> io::Result<usize> {
        let mut count = 0;
        let mut buf = [0u8; 1200];
        loop {
            match self.socket.recv_from(&mut buf) {
                Ok((len, from)) => {
                    count += 1;
                    if len >= 11 && &buf[..7] == RELAY_REG {
                        let token = u32::from_le_bytes([buf[7], buf[8], buf[9], buf[10]]);
                        self.routes.insert(token, from);
                    } else if len >= 11 && &buf[..7] == RELAY_DATA {
                        let dest = u32::from_le_bytes([buf[7], buf[8], buf[9], buf[10]]);
                        if let Some(to) = self.routes.get(&dest) {
                            let _ = self.socket.send_to(&buf[11..len], *to);
                        }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(count)
    }

    pub fn route(&self, token: u32) -> Option<SocketAddr> {
        self.routes.get(&token).copied()
    }
}

pub fn send_via_relay(
    socket: &UdpSocket,
    relay: SocketAddr,
    dest_token: u32,
    payload: &[u8],
) -> io::Result<usize> {
    let mut packet = Vec::with_capacity(11 + payload.len());
    packet.extend_from_slice(RELAY_DATA);
    packet.extend_from_slice(&dest_token.to_le_bytes());
    packet.extend_from_slice(payload);
    socket.send_to(&packet, relay)
}
