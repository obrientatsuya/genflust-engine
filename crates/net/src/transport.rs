//! Transporte UDP não-bloqueante com header de 7 bytes + ACK seletivo/retry
//! (adaptado de pixm-net/transport, ENG-12-06). Fronteira substituível:
//! `DatagramTransport` (4 métodos) tem fake em testes/contrato.

use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::ack::PeerAckState;
use crate::nat::{RELAY_DATA, RELAY_REG};
use crate::wire::MAX_PAYLOAD;

pub const HEADER_SIZE: usize = 7;
pub const MAX_PACKET_SIZE: usize = HEADER_SIZE + MAX_PAYLOAD;
const DEFAULT_RETRY: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketKind {
    Unreliable = 0x00,
    Reliable = 0x10,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketHeader {
    pub sequence: u8,
    /// ACK s? ? v?lido se o emissor j? recebeu algum pacote (bit baixo).
    pub ack_valid: bool,
    pub ack: u8,
    pub ack_bits: u32,
    pub kind: PacketKind,
}

impl PacketHeader {
    pub fn encode(&self) -> [u8; HEADER_SIZE] {
        let mut buf = [0u8; HEADER_SIZE];
        buf[0] = self.sequence;
        buf[1] = self.ack;
        buf[2..6].copy_from_slice(&self.ack_bits.to_le_bytes());
        buf[6] = self.kind as u8 | u8::from(self.ack_valid);
        buf
    }

    pub fn decode(buf: &[u8]) -> Option<Self> {
        if buf.len() < HEADER_SIZE {
            return None;
        }
        let kind = match buf[6] & 0xF0 {
            0x00 => PacketKind::Unreliable,
            0x10 => PacketKind::Reliable,
            _ => return None,
        };
        let ack_valid = buf[6] & 0x01 != 0;
        let ack_bits = u32::from_le_bytes([buf[2], buf[3], buf[4], buf[5]]);
        Some(Self {
            sequence: buf[0],
            ack_valid,
            ack: buf[1],
            ack_bits,
            kind,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboundPacket {
    pub from: SocketAddr,
    pub kind: PacketKind,
    pub payload: Vec<u8>,
}

/// Fronteira substituível de transporte (≤5 métodos, R2).
pub trait DatagramTransport {
    fn local_addr(&self) -> io::Result<SocketAddr>;
    fn send(&mut self, peer: SocketAddr, payload: &[u8], reliable: bool) -> io::Result<()>;
    fn poll(&mut self) -> io::Result<Vec<InboundPacket>>;
    fn flush_reliable(&mut self) -> io::Result<()>;
}

struct RelayLink {
    server: SocketAddr,
}

pub struct UdpTransport {
    socket: UdpSocket,
    peers: BTreeMap<SocketAddr, PeerAckState>,
    recv_buf: Box<[u8; MAX_PACKET_SIZE]>,
    relay: Option<RelayLink>,
    pub retry_interval: Duration,
    pub dropped_packets: u64,
}

/// Endere?o l?gico de peer via relay (IP n?o especificado + token na porta).
pub fn relay_peer_addr(token: u32) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), token as u16)
}

impl UdpTransport {
    pub fn bind(addr: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(Self::from_socket(socket))
    }

    pub fn from_socket(socket: UdpSocket) -> Self {
        Self {
            socket,
            peers: BTreeMap::new(),
            recv_buf: Box::new([0u8; MAX_PACKET_SIZE]),
            relay: None,
            retry_interval: DEFAULT_RETRY,
            dropped_packets: 0,
        }
    }

    /// Transporta o socket do jogo via relay UDP expl?cito (registra token).
    pub fn from_socket_relay(
        socket: UdpSocket,
        server: SocketAddr,
        local_token: u32,
    ) -> io::Result<Self> {
        let mut reg = Vec::from(&RELAY_REG[..]);
        reg.extend_from_slice(&local_token.to_le_bytes());
        socket.send_to(&reg, server)?;
        let mut transport = Self::from_socket(socket);
        transport.relay = Some(RelayLink { server });
        Ok(transport)
    }

    pub fn with_retry(mut self, retry: Duration) -> Self {
        self.retry_interval = retry;
        self
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub fn send(&mut self, peer: SocketAddr, payload: &[u8], reliable: bool) -> io::Result<()> {
        if payload.len() > MAX_PAYLOAD {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "payload too large",
            ));
        }
        let now = Instant::now();
        let retry = self.retry_interval;
        let state = self
            .peers
            .entry(peer)
            .or_insert_with(|| PeerAckState::new(retry));
        state.retry_interval = retry;
        let seq = state.on_send(reliable, payload, now);
        let (ack_valid, ack, ack_bits) = state.header_ack_fields();
        let header = PacketHeader {
            sequence: seq,
            ack_valid,
            ack,
            ack_bits,
            kind: if reliable {
                PacketKind::Reliable
            } else {
                PacketKind::Unreliable
            },
        };
        let mut packet = Vec::with_capacity(HEADER_SIZE + payload.len());
        packet.extend_from_slice(&header.encode());
        packet.extend_from_slice(payload);
        self.send_logical(peer, &packet)?;
        Ok(())
    }

    fn send_logical(&self, peer: SocketAddr, packet: &[u8]) -> io::Result<()> {
        if let Some(relay) = &self.relay
            && peer.ip().is_unspecified()
        {
            let dest = u32::from(peer.port());
            let mut out = Vec::with_capacity(11 + packet.len());
            out.extend_from_slice(RELAY_DATA);
            out.extend_from_slice(&dest.to_le_bytes());
            out.extend_from_slice(packet);
            self.socket.send_to(&out, relay.server)?;
            return Ok(());
        }
        self.socket.send_to(packet, peer)?;
        Ok(())
    }

    pub fn poll(&mut self) -> io::Result<Vec<InboundPacket>> {
        let mut inbound = Vec::new();
        loop {
            match self.socket.recv_from(self.recv_buf.as_mut()) {
                Ok((len, from)) => {
                    if len > MAX_PACKET_SIZE {
                        self.dropped_packets += 1;
                        continue;
                    }
                    let mut buf: &[u8] = &self.recv_buf[..len];
                    let mut logical_from = from;
                    if let Some(relay) = &self.relay
                        && from == relay.server
                    {
                        if buf.len() < 4 {
                            self.dropped_packets += 1;
                            continue;
                        }
                        let token = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
                        logical_from = relay_peer_addr(token);
                        buf = &buf[4..];
                    }
                    let Some(header) = PacketHeader::decode(buf) else {
                        self.dropped_packets += 1;
                        continue;
                    };
                    let payload = buf[HEADER_SIZE..].to_vec();
                    let from = logical_from;
                    let retry = self.retry_interval;
                    let state = self
                        .peers
                        .entry(from)
                        .or_insert_with(|| PeerAckState::new(retry));
                    state.retry_interval = retry;
                    state.on_recv(header.sequence);
                    if header.ack_valid {
                        state.process_remote_ack(header.ack, header.ack_bits);
                    }
                    inbound.push(InboundPacket {
                        from,
                        kind: header.kind,
                        payload,
                    });
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::Interrupted
                            | io::ErrorKind::ConnectionReset
                    ) =>
                {
                    if e.kind() != io::ErrorKind::Interrupted {
                        break;
                    }
                }
                Err(e) => return Err(e),
            }
        }
        Ok(inbound)
    }

    pub fn flush_reliable(&mut self) -> io::Result<()> {
        let now = Instant::now();
        let peers: Vec<SocketAddr> = self.peers.keys().copied().collect();
        let mut outgoing = Vec::new();
        for peer in peers {
            let Some(state) = self.peers.get_mut(&peer) else {
                continue;
            };
            let expired = state.take_expired(now);
            for (seq, data) in expired {
                let (ack_valid, ack, ack_bits) = state.header_ack_fields();
                let header = PacketHeader {
                    sequence: seq,
                    ack_valid,
                    ack,
                    ack_bits,
                    kind: PacketKind::Reliable,
                };
                let mut packet = Vec::with_capacity(HEADER_SIZE + data.len());
                packet.extend_from_slice(&header.encode());
                packet.extend_from_slice(&data);
                outgoing.push((peer, packet));
            }
        }
        for (peer, packet) in outgoing {
            self.send_logical(peer, &packet)?;
        }
        Ok(())
    }

    pub fn pending_for(&self, peer: SocketAddr) -> usize {
        self.peers.get(&peer).map_or(0, PeerAckState::pending_len)
    }
}

#[path = "transport_trait.rs"]
mod trait_impl;

#[cfg(test)]
#[path = "transport_tests.rs"]
mod tests;
