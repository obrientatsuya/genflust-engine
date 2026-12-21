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
}
