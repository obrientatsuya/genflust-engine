//! Servidor TURN (RFC 5766 subset, ENG-12-09): Allocate, Refresh,
//! CreatePermission, ChannelBind, Send/Data Indication e ChannelData com
//! autenticação long-term (REALM/NONCE + MESSAGE-INTEGRITY MD5 key).

use std::collections::BTreeMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::turn_wire::*;

#[derive(Debug, Clone)]
pub struct TurnConfig {
    pub realm: String,
    pub nonce: String,
    pub username: String,
    pub password: String,
    pub lifetime_secs: u32,
}

struct Allocation {
    relay: UdpSocket,
    relay_addr: SocketAddr,
    expires_at: Instant,
    permissions: BTreeMap<SocketAddr, Instant>,
    channels: BTreeMap<u16, SocketAddr>,
    peer_channels: BTreeMap<SocketAddr, u16>,
}

pub struct TurnServer {
    socket: UdpSocket,
    config: TurnConfig,
    allocations: BTreeMap<SocketAddr, Allocation>,
    recv_buf: Box<[u8; 2048]>,
    tx_counter: u64,
}

impl TurnServer {
    pub fn bind(addr: SocketAddr, config: TurnConfig) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            config,
            allocations: BTreeMap::new(),
            recv_buf: Box::new([0u8; 2048]),
            tx_counter: 1,
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub fn relay_addr_for(&self, client: SocketAddr) -> Option<SocketAddr> {
        self.allocations.get(&client).map(|a| a.relay_addr)
    }

    fn key(&self) -> [u8; 16] {
        long_term_key(
            &self.config.username,
            &self.config.realm,
            &self.config.password,
        )
    }

    fn challenge(&self, client: SocketAddr, msg_type: u16, txid: [u8; 12]) -> io::Result<()> {
        let err_type = msg_type | 0x0110;
        let attrs = vec![
            attr_error(401, "Unauthorized"),
            attr_realm(&self.config.realm),
            attr_nonce(&self.config.nonce),
        ];
        let pkt = TurnMessage::encode(err_type, txid, &attrs, None);
        self.socket.send_to(&pkt, client)?;
        Ok(())
    }

    fn auth(
        &self,
        buf: &[u8],
        client: SocketAddr,
        unverified: &TurnMessage,
    ) -> Result<Option<TurnMessage>, io::Error> {
        let username_ok =
            unverified.get_str(ATTR_USERNAME).as_deref() == Some(&self.config.username);
        let realm_ok = unverified.get_str(ATTR_REALM).as_deref() == Some(&self.config.realm);
        let nonce_ok = unverified.get_str(ATTR_NONCE).as_deref() == Some(&self.config.nonce);
        if !username_ok || !realm_ok || !nonce_ok || !unverified.integrity {
            self.challenge(client, unverified.msg_type, unverified.txid)?;
            return Ok(None);
        }
        let key = self.key();
        match TurnMessage::decode(buf, Some(&key)) {
            Ok(msg) => Ok(Some(msg)),
            Err(_) => {
                self.challenge(client, unverified.msg_type, unverified.txid)?;
                Ok(None)
            }
        }
    }

    /// Processa pacotes do socket principal e dos sockets relayados.
    pub fn poll_once(&mut self) -> io::Result<usize> {
        let mut count = 0;
        loop {
            match self.socket.recv_from(self.recv_buf.as_mut()) {
                Ok((len, from)) => {
                    count += 1;
                    let data = self.recv_buf[..len].to_vec();
                    self.handle_client_packet(&data, from)?;
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        count += self.drain_relays()?;
        self.cleanup();
        Ok(count)
    }

    fn handle_client_packet(&mut self, buf: &[u8], client: SocketAddr) -> io::Result<()> {
        if buf.first().is_some_and(|b| (0x40..=0x7f).contains(b)) {
            let Ok((channel, data)) = parse_channel_data(buf) else {
                return Ok(());
            };
            if let Some(alloc) = self.allocations.get(&client)
                && let Some(peer) = alloc.channels.get(&channel).copied()
                && alloc.permissions.contains_key(&peer)
            {
                let _ = alloc.relay.send_to(&data, peer);
            }
            return Ok(());
        }
        let Ok(unverified) = TurnMessage::decode(buf, None) else {
            return Ok(());
        };
        match unverified.msg_type {
            ALLOCATE_REQUEST
            | REFRESH_REQUEST
            | CREATE_PERMISSION_REQUEST
            | CHANNEL_BIND_REQUEST => {
                let Some(msg) = self.auth(buf, client, &unverified)? else {
                    return Ok(());
                };
                self.handle_request(&msg, client)
            }
            SEND_INDICATION => {
                if unverified.integrity {
                    let key = self.key();
                    if TurnMessage::decode(buf, Some(&key)).is_err() {
                        return Ok(());
                    }
                }
                let Some(peer) = unverified.get_xor_addr(ATTR_XOR_PEER) else {
                    return Ok(());
                };
                let Some(data) = unverified.get(ATTR_DATA) else {
                    return Ok(());
                };
                if let Some(alloc) = self.allocations.get(&client)
                    && alloc.permissions.contains_key(&peer)
                {
                    let _ = alloc.relay.send_to(data, peer);
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

#[path = "turn_server_ops.rs"]
mod ops;
