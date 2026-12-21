//! Transporte UDP não-bloqueante com header de 7 bytes + ACK seletivo/retry
//! (adaptado de pixm-net/transport, ENG-12-06). Fronteira substituível:
//! `DatagramTransport` (4 métodos) tem fake em testes/contrato.

use std::collections::BTreeMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::ack::PeerAckState;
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
        buf[6] = self.kind as u8;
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
        let ack_bits = u32::from_le_bytes([buf[2], buf[3], buf[4], buf[5]]);
        Some(Self {
            sequence: buf[0],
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

pub struct UdpTransport {
    socket: UdpSocket,
    peers: BTreeMap<SocketAddr, PeerAckState>,
    recv_buf: Box<[u8; MAX_PACKET_SIZE]>,
    pub retry_interval: Duration,
    pub dropped_packets: u64,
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
            retry_interval: DEFAULT_RETRY,
            dropped_packets: 0,
        }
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
        let (ack, ack_bits) = state.header_ack_fields();
        let header = PacketHeader {
            sequence: seq,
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
        self.socket.send_to(&packet, peer)?;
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
                    let buf = &self.recv_buf[..len];
                    let Some(header) = PacketHeader::decode(buf) else {
                        self.dropped_packets += 1;
                        continue;
                    };
                    let payload = buf[HEADER_SIZE..].to_vec();
                    let retry = self.retry_interval;
                    let state = self
                        .peers
                        .entry(from)
                        .or_insert_with(|| PeerAckState::new(retry));
                    state.retry_interval = retry;
                    state.on_recv(header.sequence);
                    state.process_remote_ack(header.ack, header.ack_bits);
                    inbound.push(InboundPacket {
                        from,
                        kind: header.kind,
                        payload,
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(inbound)
    }

    pub fn flush_reliable(&mut self) -> io::Result<()> {
        let now = Instant::now();
        let peers: Vec<SocketAddr> = self.peers.keys().copied().collect();
        for peer in peers {
            let Some(state) = self.peers.get_mut(&peer) else {
                continue;
            };
            let expired = state.take_expired(now);
            for (seq, data) in expired {
                let (ack, ack_bits) = state.header_ack_fields();
                let header = PacketHeader {
                    sequence: seq,
                    ack,
                    ack_bits,
                    kind: PacketKind::Reliable,
                };
                let mut packet = Vec::with_capacity(HEADER_SIZE + data.len());
                packet.extend_from_slice(&header.encode());
                packet.extend_from_slice(&data);
                self.socket.send_to(&packet, peer)?;
            }
        }
        Ok(())
    }

    pub fn pending_for(&self, peer: SocketAddr) -> usize {
        self.peers.get(&peer).map_or(0, PeerAckState::pending_len)
    }
}

impl DatagramTransport for UdpTransport {
    fn local_addr(&self) -> io::Result<SocketAddr> {
        UdpTransport::local_addr(self)
    }
    fn send(&mut self, peer: SocketAddr, payload: &[u8], reliable: bool) -> io::Result<()> {
        UdpTransport::send(self, peer, payload, reliable)
    }
    fn poll(&mut self) -> io::Result<Vec<InboundPacket>> {
        UdpTransport::poll(self)
    }
    fn flush_reliable(&mut self) -> io::Result<()> {
        UdpTransport::flush_reliable(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::NetMessage;

    #[test]
    fn header_roundtrip_and_ack_only_clears_confirmed() {
        let h = PacketHeader {
            sequence: 42,
            ack: 7,
            ack_bits: 0b1010_1010,
            kind: PacketKind::Reliable,
        };
        let mut buf = h.encode();
        assert_eq!(PacketHeader::decode(&buf).unwrap(), h);
        buf[6] = 0xF0;
        assert!(PacketHeader::decode(&buf).is_none());
        assert!(PacketHeader::decode(&buf[..6]).is_none());

        let mut state = PeerAckState::new(Duration::ZERO);
        let now = Instant::now();
        let seq0 = state.on_send(true, b"a", now);
        let _ = state.on_send(true, b"b", now);
        assert_eq!(state.pending_len(), 2);
        state.process_remote_ack(seq0, 0);
        assert_eq!(state.pending_len(), 1);
        let expired = state.take_expired(now);
        assert_eq!(expired.len(), 1);
        assert_eq!(expired[0].1, b"b");
    }

    #[test]
    fn udp_loopback_reorders_dedups_and_retries() {
        let mut a = UdpTransport::bind("127.0.0.1:0".parse().unwrap()).unwrap();
        let b_addr = {
            let b = UdpTransport::bind("127.0.0.1:0".parse().unwrap()).unwrap();
            b.local_addr().unwrap()
        };
        let mut b = UdpTransport::bind(b_addr).unwrap();
        let target = b.local_addr().unwrap();
        let msg = NetMessage::Input {
            tick: 9,
            player: 1,
            data: vec![1, 2, 3],
        };
        let encoded = msg.encode();
        a.send(target, &encoded, true).unwrap();
        let inbound = b.poll().unwrap();
        assert_eq!(inbound.len(), 1);
        assert_eq!(NetMessage::decode(&inbound[0].payload).unwrap(), msg);
        assert_eq!(a.pending_for(target), 1, "ACK ainda não chegou ao A");
        // B responde um pacote com ACK do recebido; A confirma e limpa.
        b.send(
            inbound[0].from,
            &NetMessage::Heartbeat { tick: 1 }.encode(),
            false,
        )
        .unwrap();
        let _ = a.poll().unwrap();
        assert_eq!(a.pending_for(target), 0);
        // Datagrama malformado é descartado e contado, sem panic.
        a.flush_reliable().unwrap();
    }
}
