//! Tipos, credenciais e candidatos ICE (ENG-12-09).

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::Instant;

use crate::nat::NatError;

/// Fronteira de socket para ICE (UdpSocket real ou NAT/proxy simulado).
pub trait PacketSocket {
    fn send_to(&self, buf: &[u8], dst: SocketAddr) -> io::Result<usize>;
    fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)>;
    fn local_addr(&self) -> io::Result<SocketAddr>;
}

impl PacketSocket for UdpSocket {
    fn send_to(&self, buf: &[u8], dst: SocketAddr) -> io::Result<usize> {
        UdpSocket::send_to(self, buf, dst)
    }
    fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        UdpSocket::recv_from(self, buf)
    }
    fn local_addr(&self) -> io::Result<SocketAddr> {
        UdpSocket::local_addr(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IceRole {
    Controlling,
    Controlled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IceCredentials {
    pub ufrag: String,
    pub pwd: String,
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

impl IceCredentials {
    /// Credenciais aleatórias (getrandom): ufrag 8 bytes, pwd 24 bytes.
    pub fn random() -> Result<Self, NatError> {
        let mut bytes = [0u8; 32];
        getrandom::getrandom(&mut bytes).map_err(|e| NatError::Io(format!("getrandom: {e}")))?;
        Ok(Self {
            ufrag: hex(&bytes[..8]),
            pwd: hex(&bytes[8..]),
        })
    }

    /// Credenciais determinísticas (testes/reprodutibilidade).
    pub fn from_seed(seed: &[u8]) -> Self {
        let mut bytes = [0u8; 32];
        let mut state = 0xcbf2_9ce4_8422_2325u64;
        for (i, slot) in bytes.iter_mut().enumerate() {
            for b in seed {
                state ^= u64::from(*b);
                state = state.wrapping_mul(0x100_0000_01b3);
            }
            state ^= i as u64;
            *slot = (state >> ((i % 8) * 8)) as u8;
        }
        Self {
            ufrag: hex(&bytes[..8]),
            pwd: hex(&bytes[8..]),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CandidateKind {
    Host,
    PeerReflexive,
    ServerReflexive,
    Relay,
}

impl CandidateKind {
    pub(crate) fn type_preference(self) -> u32 {
        match self {
            Self::Host => 126,
            Self::PeerReflexive => 110,
            Self::ServerReflexive => 100,
            Self::Relay => 0,
        }
    }

    pub(crate) fn rank(self) -> u8 {
        match self {
            Self::Host => 0,
            Self::PeerReflexive => 1,
            Self::ServerReflexive => 2,
            Self::Relay => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    pub kind: CandidateKind,
    pub addr: SocketAddr,
}

impl Candidate {
    pub fn new(kind: CandidateKind, addr: SocketAddr) -> Self {
        Self { kind, addr }
    }

    /// Fórmula ICE: type_pref<<24 | local_pref<<8 | (256-component).
    pub fn priority(&self, component: u16, local_pref: u16) -> u32 {
        (self.kind.type_preference() << 24)
            | ((u32::from(local_pref) & 0xffff) << 8)
            | (256u32.saturating_sub(u32::from(component)) & 0xff)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairState {
    Waiting,
    InProgress,
    Succeeded,
    Failed,
}

#[derive(Debug, Clone, Copy)]
pub struct CandidatePair {
    pub local: Candidate,
    pub remote: Candidate,
    pub priority: u64,
    pub state: PairState,
    pub nominated: bool,
    pub(crate) attempts: u8,
    pub(crate) last_sent: Option<Instant>,
    pub(crate) txid: Option<[u8; 12]>,
    pub(crate) nomination_sent: bool,
}

pub(crate) fn pair_priority(local: &Candidate, remote: &Candidate) -> u64 {
    let g = u64::from(local.priority(1, 65535));
    let d = u64::from(remote.priority(1, 65535));
    (g.min(d) << 32) | g.max(d)
}
