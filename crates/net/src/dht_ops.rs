//! Opera??es internas do n? DHT (ENG-12-08): registros, TTL, peers e envio.

use super::*;

impl DhtNode {
    pub(super) fn store_local(&mut self, room: [u8; 32], record: RoomRecord, origin_node: u64) {
        if self.records.len() >= MAX_RECORDS
            && !self.records.contains_key(&room)
            && let Some(oldest) = self
                .records
                .iter()
                .min_by_key(|(_, r)| r.expires_at)
                .map(|(key, _)| *key)
        {
            self.records.remove(&oldest);
        }
        let expires_at = Instant::now() + Duration::from_millis(u64::from(record.ttl_ms));
        self.records.insert(
            room,
            StoredRecord {
                record,
                expires_at,
                origin_node,
            },
        );
    }

    pub(super) fn expire(&mut self, now: Instant) {
        self.records.retain(|_, r| r.expires_at > now);
    }

    pub(super) fn add_peer(&mut self, id: u64, addr: SocketAddr) {
        if id == self.node_id || addr.port() == 0 {
            return;
        }
        self.known.insert(id, addr);
        if self.known.len() > K_BUCKET {
            let target = self.node_id;
            let mut ids: Vec<u64> = self.known.keys().copied().collect();
            ids.sort_by_key(|id| id ^ target);
            ids.truncate(K_BUCKET);
            let keep: BTreeSet<u64> = ids.into_iter().collect();
            self.known.retain(|id, _| keep.contains(id));
        }
    }

    pub(super) fn closest_peers(&self, target: u64, limit: usize) -> Vec<(u64, SocketAddr)> {
        let mut peers: Vec<(u64, SocketAddr)> =
            self.known.iter().map(|(id, addr)| (*id, *addr)).collect();
        peers.sort_by_key(|(id, _)| id ^ target);
        peers.truncate(limit);
        peers
    }

    pub(super) fn send_to_peers(&self, msg: &DhtMessage) {
        let mut sent = BTreeSet::new();
        for addr in self.known.values().chain(self.bootstrap.iter()) {
            if sent.insert(*addr) {
                let _ = self.send(msg, *addr);
            }
        }
    }

    pub(super) fn send(&self, msg: &DhtMessage, to: SocketAddr) -> Result<(), DhtError> {
        let bytes = msg.encode();
        if bytes.len() > MAX_DHT_PACKET {
            return Err(DhtError::Malformed("pacote dht grande".into()));
        }
        self.socket.send_to(&bytes, to)?;
        Ok(())
    }

    pub fn rejected_packets(&self) -> u64 {
        self.rejected
    }

    /// Anuncia sala com credenciais ICE assinadas no registro.
    pub fn announce_with_ice(
        &mut self,
        room: [u8; 32],
        addr: SocketAddr,
        player: u8,
        ttl: Duration,
        ice_ufrag: &str,
        ice_pwd: &str,
    ) -> Result<(), DhtError> {
        self.announce_full(room, addr, player, ttl, ice_ufrag, ice_pwd, None)
    }

    /// Anuncia sala com credenciais ICE e endere?o relay TURN opcional.
    #[allow(clippy::too_many_arguments)]
    pub fn announce_full(
        &mut self,
        room: [u8; 32],
        addr: SocketAddr,
        player: u8,
        ttl: Duration,
        ice_ufrag: &str,
        ice_pwd: &str,
        relay_addr: Option<SocketAddr>,
    ) -> Result<(), DhtError> {
        if self.known.is_empty() && self.bootstrap.is_empty() {
            return Err(DhtError::Offline);
        }
        let ttl_ms = (ttl.as_millis().min(u128::from(MAX_ROOM_TTL_MS))) as u32;
        if ttl_ms == 0 {
            return Err(DhtError::Malformed("ttl zero".into()));
        }
        let record = crate::dht_codec::sign_record_full(
            self.signing_seed,
            room,
            addr,
            player,
            ttl_ms,
            ice_ufrag,
            ice_pwd,
            relay_addr,
        );
        self.store_local(room, record.clone(), self.node_id);
        let msg = DhtMessage::Store {
            id: self.node_id,
            room,
            record,
        };
        self.send_to_peers(&msg);
        Ok(())
    }

    /// Resolve a sala e devolve o registro assinado (com credenciais ICE).
    pub fn resolve_record(
        &mut self,
        room: [u8; 32],
        timeout: Duration,
    ) -> Result<Option<RoomRecord>, DhtError> {
        self.expire(Instant::now());
        if let Some(record) = self.records.get(&room) {
            return Ok(Some(record.record.clone()));
        }
        if self.known.is_empty() && self.bootstrap.is_empty() {
            return Err(DhtError::Offline);
        }
        let deadline = Instant::now() + timeout;
        let mut queried = BTreeSet::new();
        let find_value = DhtMessage::FindValue {
            id: self.node_id,
            room,
        };
        let find_node = DhtMessage::FindNode {
            id: self.node_id,
            target: self.node_id,
        };
        loop {
            let targets: Vec<SocketAddr> = self
                .known
                .values()
                .chain(self.bootstrap.iter())
                .copied()
                .filter(|addr| !queried.contains(addr))
                .collect();
            for addr in targets {
                queried.insert(addr);
                let _ = self.send(&find_value, addr);
                if queried.len() <= K_BUCKET {
                    let _ = self.send(&find_node, addr);
                }
            }
            self.poll_once()?;
            if let Some(record) = self.records.get(&room) {
                return Ok(Some(record.record.clone()));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            std::thread::yield_now();
        }
    }

    pub fn resolve(
        &mut self,
        room: [u8; 32],
        timeout: Duration,
    ) -> Result<Option<SocketAddr>, DhtError> {
        Ok(self.resolve_record(room, timeout)?.map(|r| r.addr))
    }
}
