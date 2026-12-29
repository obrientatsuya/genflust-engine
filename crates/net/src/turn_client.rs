//! Cliente TURN (RFC 5766 subset, ENG-12-09): Allocate/Refresh com challenge
//! long-term (401 + REALM/NONCE + MESSAGE-INTEGRITY), CreatePermission,
//! ChannelBind, ChannelData e Send/Data Indication sobre o socket do jogo.

use std::collections::BTreeMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::turn_wire::*;

#[derive(Debug, Clone)]
pub struct TurnClientConfig {
    pub server: SocketAddr,
    pub username: String,
    pub password: String,
    pub lifetime_secs: u32,
}

#[derive(Debug, Clone)]
pub struct TurnClient {
    config: TurnClientConfig,
    realm: Option<String>,
    nonce: Option<String>,
    tx_counter: u64,
    relayed: Option<SocketAddr>,
    mapped: Option<SocketAddr>,
    expires_at: Option<Instant>,
    permissions: BTreeMap<SocketAddr, Instant>,
    channels: BTreeMap<SocketAddr, u16>,
    peers: BTreeMap<u16, SocketAddr>,
}

impl TurnClient {
    pub fn new(config: TurnClientConfig) -> Self {
        Self {
            config,
            realm: None,
            nonce: None,
            tx_counter: 1,
            relayed: None,
            mapped: None,
            expires_at: None,
            permissions: BTreeMap::new(),
            channels: BTreeMap::new(),
            peers: BTreeMap::new(),
        }
    }

    pub fn server_addr(&self) -> SocketAddr {
        self.config.server
    }

    pub fn relayed_addr(&self) -> Option<SocketAddr> {
        self.relayed
    }

    pub fn mapped_addr(&self) -> Option<SocketAddr> {
        self.mapped
    }

    pub fn channel_for(&self, peer: SocketAddr) -> Option<u16> {
        self.channels.get(&peer).copied()
    }

    pub fn needs_refresh(&self, now: Instant) -> bool {
        self.expires_at
            .is_some_and(|exp| exp.saturating_duration_since(now) < Duration::from_secs(10))
    }

    fn key(&self) -> Option<[u8; 16]> {
        let realm = self.realm.as_deref()?;
        Some(long_term_key(
            &self.config.username,
            realm,
            &self.config.password,
        ))
    }

    fn auth_attrs(&self) -> Vec<(u16, Vec<u8>)> {
        let (Some(realm), Some(nonce)) = (&self.realm, &self.nonce) else {
            return Vec::new();
        };
        vec![
            attr_username(&self.config.username),
            attr_realm(realm),
            attr_nonce(nonce),
        ]
    }

    fn request(
        &mut self,
        socket: &UdpSocket,
        request_type: u16,
        success_type: u16,
        error_type: u16,
        attrs: &[(u16, Vec<u8>)],
        timeout: Duration,
    ) -> Result<TurnMessage, TurnError> {
        for attempt in 0..2 {
            self.tx_counter = self.tx_counter.wrapping_add(1);
            let txid = txid_from_counter(self.tx_counter);
            let mut all = attrs.to_vec();
            all.extend(self.auth_attrs());
            let key = self.key();
            let pkt = TurnMessage::encode(request_type, txid, &all, key.as_ref().map(|k| &k[..]));
            socket
                .send_to(&pkt, self.config.server)
                .map_err(|e| TurnError::Io(e.to_string()))?;
            let deadline = Instant::now() + timeout;
            let mut buf = [0u8; 2048];
            loop {
                match socket.recv_from(&mut buf) {
                    Ok((len, from)) => {
                        if from != self.config.server {
                            continue;
                        }
                        let Ok(unverified) = TurnMessage::decode(&buf[..len], None) else {
                            continue;
                        };
                        if unverified.txid != txid {
                            continue;
                        }
                        if let Some(code) = unverified.error_code() {
                            if code == 401 && attempt == 0 {
                                self.realm = unverified.get_str(ATTR_REALM);
                                self.nonce = unverified.get_str(ATTR_NONCE);
                                if self.realm.is_some() && self.nonce.is_some() {
                                    break;
                                }
                            }
                            if unverified.msg_type == error_type {
                                return Err(TurnError::Unauthorized);
                            }
                            return Err(TurnError::Protocol(format!("TURN erro {code}")));
                        }
                        if unverified.msg_type == success_type {
                            let verified = match key {
                                Some(k) => TurnMessage::decode(&buf[..len], Some(&k))?,
                                None => unverified,
                            };
                            return Ok(verified);
                        }
                    }
                    Err(e)
                        if matches!(
                            e.kind(),
                            io::ErrorKind::WouldBlock
                                | io::ErrorKind::TimedOut
                                | io::ErrorKind::ConnectionReset
                        ) =>
                    {
                        if Instant::now() >= deadline {
                            return Err(TurnError::Timeout);
                        }
                        std::thread::yield_now();
                    }
                    Err(e) => return Err(TurnError::Io(e.to_string())),
                }
            }
        }
        Err(TurnError::Unauthorized)
    }
}

#[path = "turn_client_ops.rs"]
mod ops;
