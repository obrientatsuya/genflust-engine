//! Opera??es de aloca??o/relay do servidor TURN (ENG-12-09).

use super::*;

impl TurnServer {
    pub(super) fn handle_request(
        &mut self,
        msg: &TurnMessage,
        client: SocketAddr,
    ) -> io::Result<()> {
        let key = self.key();
        let txid = msg.txid;
        match msg.msg_type {
            ALLOCATE_REQUEST => {
                if let Some(tr) = msg.get(ATTR_REQUESTED_TRANSPORT)
                    && tr.first().copied() != Some(17)
                {
                    let pkt = TurnMessage::encode(
                        ALLOCATE_ERROR,
                        txid,
                        &[attr_error(442, "Unsupported Transport")],
                        Some(&key),
                    );
                    return self.socket.send_to(&pkt, client).map(|_| ());
                }
                let lifetime = msg
                    .get_u32(ATTR_LIFETIME)
                    .unwrap_or(self.config.lifetime_secs)
                    .clamp(1, 3600);
                if !self.allocations.contains_key(&client) {
                    let bind_addr: SocketAddr = if self.socket.local_addr()?.ip().is_loopback() {
                        "127.0.0.1:0".parse().expect("addr")
                    } else {
                        "0.0.0.0:0".parse().expect("addr")
                    };
                    let relay = UdpSocket::bind(bind_addr)?;
                    relay.set_nonblocking(true)?;
                    let relay_addr = relay.local_addr()?;
                    self.allocations.insert(
                        client,
                        Allocation {
                            relay,
                            relay_addr,
                            expires_at: Instant::now() + Duration::from_secs(u64::from(lifetime)),
                            permissions: BTreeMap::new(),
                            channels: BTreeMap::new(),
                            peer_channels: BTreeMap::new(),
                        },
                    );
                } else if let Some(alloc) = self.allocations.get_mut(&client) {
                    alloc.expires_at = Instant::now() + Duration::from_secs(u64::from(lifetime));
                }
                let relay_addr = self.allocations[&client].relay_addr;
                let attrs = vec![
                    xor_addr_attr(ATTR_XOR_RELAYED, relay_addr),
                    xor_addr_attr(ATTR_XOR_MAPPED, client),
                    attr_lifetime(lifetime),
                ];
                let pkt = TurnMessage::encode(ALLOCATE_SUCCESS, txid, &attrs, Some(&key));
                self.socket.send_to(&pkt, client).map(|_| ())
            }
            REFRESH_REQUEST => {
                let lifetime = msg
                    .get_u32(ATTR_LIFETIME)
                    .unwrap_or(self.config.lifetime_secs);
                if lifetime == 0 {
                    self.allocations.remove(&client);
                } else if let Some(alloc) = self.allocations.get_mut(&client) {
                    alloc.expires_at =
                        Instant::now() + Duration::from_secs(u64::from(lifetime.min(3600)));
                }
                let attrs = vec![attr_lifetime(lifetime.min(3600))];
                let pkt = TurnMessage::encode(REFRESH_SUCCESS, txid, &attrs, Some(&key));
                self.socket.send_to(&pkt, client).map(|_| ())
            }
            CREATE_PERMISSION_REQUEST => {
                let Some(peer) = msg.get_xor_addr(ATTR_XOR_PEER) else {
                    return Ok(());
                };
                let Some(alloc) = self.allocations.get_mut(&client) else {
                    let pkt = TurnMessage::encode(
                        CREATE_PERMISSION_ERROR,
                        txid,
                        &[attr_error(437, "Allocation Mismatch")],
                        Some(&key),
                    );
                    return self.socket.send_to(&pkt, client).map(|_| ());
                };
                alloc.permissions.insert(
                    peer,
                    Instant::now() + Duration::from_secs(u64::from(self.config.lifetime_secs)),
                );
                let pkt = TurnMessage::encode(CREATE_PERMISSION_SUCCESS, txid, &[], Some(&key));
                self.socket.send_to(&pkt, client).map(|_| ())
            }
            CHANNEL_BIND_REQUEST => {
                let Some(channel) = msg
                    .get(ATTR_CHANNEL_NUMBER)
                    .and_then(|v| (v.len() >= 2).then(|| u16::from_be_bytes([v[0], v[1]])))
                else {
                    return Ok(());
                };
                let Some(peer) = msg.get_xor_addr(ATTR_XOR_PEER) else {
                    return Ok(());
                };
                if !(CHANNEL_DATA_BASE..=0x7fff).contains(&channel) {
                    let pkt = TurnMessage::encode(
                        CHANNEL_BIND_ERROR,
                        txid,
                        &[attr_error(400, "Bad Request")],
                        Some(&key),
                    );
                    return self.socket.send_to(&pkt, client).map(|_| ());
                }
                let Some(alloc) = self.allocations.get_mut(&client) else {
                    let pkt = TurnMessage::encode(
                        CHANNEL_BIND_ERROR,
                        txid,
                        &[attr_error(437, "Allocation Mismatch")],
                        Some(&key),
                    );
                    return self.socket.send_to(&pkt, client).map(|_| ());
                };
                alloc.channels.insert(channel, peer);
                alloc.peer_channels.insert(peer, channel);
                alloc.permissions.insert(
                    peer,
                    Instant::now() + Duration::from_secs(u64::from(self.config.lifetime_secs)),
                );
                let pkt = TurnMessage::encode(CHANNEL_BIND_SUCCESS, txid, &[], Some(&key));
                self.socket.send_to(&pkt, client).map(|_| ())
            }
            _ => Ok(()),
        }
    }

    pub(super) fn drain_relays(&mut self) -> io::Result<usize> {
        let mut count = 0;
        let clients: Vec<SocketAddr> = self.allocations.keys().copied().collect();
        let mut buf = [0u8; 2048];
        for client in clients {
            let Some(alloc) = self.allocations.get(&client) else {
                continue;
            };
            loop {
                match alloc.relay.recv_from(&mut buf) {
                    Ok((len, peer)) => {
                        count += 1;
                        if !alloc.permissions.contains_key(&peer) {
                            continue;
                        }
                        if let Some(channel) = alloc.peer_channels.get(&peer).copied() {
                            let pkt = encode_channel_data(channel, &buf[..len]);
                            let _ = self.socket.send_to(&pkt, client);
                        } else {
                            self.tx_counter = self.tx_counter.wrapping_add(1);
                            let attrs =
                                vec![xor_addr_attr(ATTR_XOR_PEER, peer), attr_data(&buf[..len])];
                            let pkt = TurnMessage::encode(
                                DATA_INDICATION,
                                txid_from_counter(self.tx_counter),
                                &attrs,
                                None,
                            );
                            let _ = self.socket.send_to(&pkt, client);
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
        }
        Ok(count)
    }

    pub(super) fn cleanup(&mut self) {
        let now = Instant::now();
        self.allocations.retain(|_, a| a.expires_at > now);
        for alloc in self.allocations.values_mut() {
            alloc.permissions.retain(|_, exp| *exp > now);
        }
    }
}
