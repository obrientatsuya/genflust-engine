//! Nó DHT Kademlia-lite sobre UDP (ENG-12-08): tabela de peers por distância
//! XOR, STORE/FIND_VALUE/FIND_NODE/NODES/REVOKE reais, bootstrap configurável
//! e TTL limitado. Substitui o stub sem `announce/resolve` só-log.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::dht_codec::{DhtMessage, K_BUCKET, MAX_DHT_PACKET, RoomRecord, sign_record};

const MAX_ROOM_TTL_MS: u32 = 300_000;
const MAX_RECORDS: usize = 256;

pub use crate::dht_base::DhtError;

struct StoredRecord {
    record: RoomRecord,
    expires_at: Instant,
    origin_node: u64,
}

pub struct DhtNode {
    socket: UdpSocket,
    node_id: u64,
    bootstrap: Vec<SocketAddr>,
    known: BTreeMap<u64, SocketAddr>,
    records: BTreeMap<[u8; 32], StoredRecord>,
    recv_buf: Box<[u8; MAX_DHT_PACKET]>,
    signing_seed: [u8; 32],
    rejected: u64,
}

#[path = "dht_ops.rs"]
mod ops;

impl DhtNode {
    pub fn bind(
        addr: SocketAddr,
        node_id: u64,
        bootstrap: Vec<SocketAddr>,
    ) -> Result<Self, DhtError> {
        let mut seed = [0u8; 32];
        let mut state = node_id ^ 0x9e37_79b9_7f4a_7c15;
        for chunk in seed.chunks_mut(8) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            chunk.copy_from_slice(&state.to_le_bytes());
        }
        Self::bind_with_seed(addr, node_id, bootstrap, seed)
    }

    /// Bind com seed Ed25519 expl?cita (32 bytes) para identidade DHT.
    pub fn bind_with_seed(
        addr: SocketAddr,
        node_id: u64,
        bootstrap: Vec<SocketAddr>,
        signing_seed: [u8; 32],
    ) -> Result<Self, DhtError> {
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            node_id,
            bootstrap,
            known: BTreeMap::new(),
            records: BTreeMap::new(),
            recv_buf: Box::new([0u8; MAX_DHT_PACKET]),
            signing_seed,
            rejected: 0,
        })
    }

    pub fn local_addr(&self) -> Result<SocketAddr, DhtError> {
        Ok(self.socket.local_addr()?)
    }

    pub fn node_id(&self) -> u64 {
        self.node_id
    }

    pub fn known_peers(&self) -> Vec<(u64, SocketAddr)> {
        self.known.iter().map(|(id, addr)| (*id, *addr)).collect()
    }

    pub fn bootstrap_nodes(&self) -> &[SocketAddr] {
        &self.bootstrap
    }

    /// Anuncia uma sala (STORE local + K peers mais próximos/bootstrap).
    pub fn announce(
        &mut self,
        room: [u8; 32],
        addr: SocketAddr,
        player: u8,
        ttl: Duration,
    ) -> Result<(), DhtError> {
        if self.known.is_empty() && self.bootstrap.is_empty() {
            return Err(DhtError::Offline);
        }
        let ttl_ms = (ttl.as_millis().min(u128::from(MAX_ROOM_TTL_MS))) as u32;
        if ttl_ms == 0 {
            return Err(DhtError::Malformed("ttl zero".into()));
        }
        let record = sign_record(self.signing_seed, room, addr, player, ttl_ms);
        self.store_local(room, record.clone(), self.node_id);
        let msg = DhtMessage::Store {
            id: self.node_id,
            room,
            record,
        };
        self.send_to_peers(&msg);
        Ok(())
    }

    /// Resolve a sala: local primeiro; senão consulta bootstrap/peers (e peers
    /// devolvidos por FIND_NODE) até o timeout; ausência devolve `Ok(None)`.
    pub fn resolve(
        &mut self,
        room: [u8; 32],
        timeout: Duration,
    ) -> Result<Option<SocketAddr>, DhtError> {
        self.expire(Instant::now());
        if let Some(record) = self.records.get(&room) {
            return Ok(Some(record.record.addr));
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
                return Ok(Some(record.record.addr));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            std::thread::yield_now();
        }
    }

    /// Remove anúncio local e propaga REVOKE aos peers conhecidos.
    pub fn revoke(&mut self, room: [u8; 32]) -> Result<(), DhtError> {
        self.records.remove(&room);
        if self.known.is_empty() && self.bootstrap.is_empty() {
            return Err(DhtError::Offline);
        }
        let msg = DhtMessage::Revoke {
            id: self.node_id,
            room,
        };
        self.send_to_peers(&msg);
        Ok(())
    }

    /// Drena o socket e processa mensagens (chamar periodicamente no host).
    pub fn poll_once(&mut self) -> Result<usize, DhtError> {
        let mut count = 0;
        loop {
            match self.socket.recv_from(self.recv_buf.as_mut()) {
                Ok((len, from)) => {
                    count += 1;
                    if let Ok(msg) = DhtMessage::decode(&self.recv_buf[..len]) {
                        if self.handle_message(msg, from).is_err() {
                            self.rejected += 1;
                        }
                    } else {
                        self.rejected += 1;
                    }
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
                Err(e) => return Err(DhtError::Io(e.to_string())),
            }
        }
        self.expire(Instant::now());
        Ok(count)
    }

    /// Processa um datagrama já recebido (canal de teste/driver sem UDP).
    pub fn handle_datagram(&mut self, bytes: &[u8], from: SocketAddr) -> Result<(), DhtError> {
        let msg = DhtMessage::decode(bytes).map_err(|e| DhtError::Malformed(e.to_string()))?;
        self.handle_message(msg, from)
    }

    fn handle_message(&mut self, msg: DhtMessage, from: SocketAddr) -> Result<(), DhtError> {
        let id = match &msg {
            DhtMessage::Ping { id }
            | DhtMessage::Pong { id }
            | DhtMessage::Store { id, .. }
            | DhtMessage::FindValue { id, .. }
            | DhtMessage::Value { id, .. }
            | DhtMessage::Revoke { id, .. }
            | DhtMessage::FindNode { id, .. }
            | DhtMessage::Nodes { id, .. } => *id,
        };
        if id != self.node_id {
            self.add_peer(id, from);
        }
        match msg {
            DhtMessage::Ping { id } => {
                let _ = self.send(&DhtMessage::Pong { id: self.node_id }, from);
                let _ = id;
            }
            DhtMessage::Pong { .. } => {}
            DhtMessage::Store { room, record, .. } => {
                if record.ttl_ms == 0
                    || record.ttl_ms > MAX_ROOM_TTL_MS
                    || record.addr.port() == 0
                    || !record.verify(&room)
                {
                    return Err(DhtError::Malformed(
                        "registro DHT inv?lido/assinatura".into(),
                    ));
                }
                self.store_local(room, record, id);
            }
            DhtMessage::FindValue { room, .. } => {
                self.expire(Instant::now());
                let record = self.records.get(&room).map(|r| r.record.clone());
                let reply = DhtMessage::Value {
                    id: self.node_id,
                    room,
                    record,
                };
                let _ = self.send(&reply, from);
            }
            DhtMessage::Value { room, record, .. } => {
                if let Some(rec) = record {
                    if rec.ttl_ms == 0 || rec.ttl_ms > MAX_ROOM_TTL_MS || !rec.verify(&room) {
                        return Err(DhtError::Malformed(
                            "registro DHT inv?lido/assinatura".into(),
                        ));
                    }
                    self.store_local(room, rec, id);
                }
            }
            DhtMessage::Revoke { room, .. } => {
                if self.records.get(&room).is_some_and(|r| r.origin_node == id) {
                    self.records.remove(&room);
                }
            }
            DhtMessage::FindNode { target, .. } => {
                let peers = self.closest_peers(target, K_BUCKET);
                let reply = DhtMessage::Nodes {
                    id: self.node_id,
                    target,
                    peers,
                };
                let _ = self.send(&reply, from);
            }
            DhtMessage::Nodes { peers, .. } => {
                for (peer_id, addr) in peers {
                    if peer_id != self.node_id {
                        self.add_peer(peer_id, addr);
                    }
                }
            }
        }
        Ok(())
    }
}
