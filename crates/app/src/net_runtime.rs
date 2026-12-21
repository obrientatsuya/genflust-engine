//! Runtime de rede opcional (ENG-12-11, feature `net`): liga `SessionCore`,
//! `UdpTransport` e `ProjectSim` no mesmo tick determinístico. Handshake e
//! erros de protocolo são explícitos (E190–E194) — sem fallback silencioso.

use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;
use std::time::Duration;

use api::EngineError;
use net::{DhtNode, NetMessage, SessionConfig, SessionCore, SessionError, UdpTransport, WireError};

use crate::net_adapter::ProjectSim;

type DhtAnnounce = (
    [u8; 32],
    SocketAddr,
    u8,
    Duration,
    String,
    String,
    Option<SocketAddr>,
);

pub struct NetRuntime {
    session: SessionCore<ProjectSim>,
    transport: UdpTransport,
    peers: BTreeMap<u8, SocketAddr>,
    by_addr: BTreeMap<SocketAddr, u8>,
    hello_peers: BTreeSet<u8>,
    dht: Option<DhtNode>,
    dht_announce: Option<DhtAnnounce>,
    dht_ticks: u64,
}

fn cfg_err(code: &'static str, e: impl std::fmt::Display, fix: impl Into<String>) -> EngineError {
    EngineError::new(code, e.to_string(), fix.into())
}

fn map_session_error(e: SessionError) -> EngineError {
    match e {
        SessionError::Handshake(msg) => EngineError::new(
            "E194",
            format!("handshake de rede rejeitado: {msg}"),
            "use o mesmo protocolo, sala, seed, assets, código e backend math nos peers",
        ),
        SessionError::InvalidPeer(p) | SessionError::InvalidSender { from: p, .. } => {
            EngineError::new(
                "E192",
                format!("peer/remetente inválido: {p}"),
                "confira o player id",
            )
        }
        other => EngineError::new(
            "E193",
            format!("erro de sessão: {other}"),
            "regere o snapshot/rede",
        ),
    }
}

impl NetRuntime {
    pub fn bind(
        addr: SocketAddr,
        config: SessionConfig,
        project: crate::Project,
    ) -> Result<Self, EngineError> {
        let transport = UdpTransport::bind(addr)
            .map_err(|e| cfg_err("E191", e, "use um endereço UDP local livre"))?;
        let sim =
            ProjectSim::try_new(project).map_err(|e| EngineError::new(e.code, e.msg, e.fix))?;
        let session = SessionCore::new(config, sim).map_err(map_session_error)?;
        Ok(Self::assemble(
            session,
            transport,
            BTreeMap::new(),
            None,
            None,
        ))
    }

    pub(crate) fn assemble(
        session: SessionCore<ProjectSim>,
        transport: UdpTransport,
        peers: BTreeMap<u8, SocketAddr>,
        dht: Option<DhtNode>,
        dht_announce: Option<DhtAnnounce>,
    ) -> Self {
        let mut by_addr = BTreeMap::new();
        for (id, addr) in &peers {
            by_addr.insert(*addr, *id);
        }
        Self {
            session,
            transport,
            peers,
            by_addr,
            hello_peers: BTreeSet::new(),
            dht,
            dht_announce,
            dht_ticks: 0,
        }
    }

    pub fn local_addr(&self) -> Result<SocketAddr, EngineError> {
        self.transport
            .local_addr()
            .map_err(|e| cfg_err("E191", e, "confira o socket UDP"))
    }

    pub fn add_peer(&mut self, id: u8, addr: SocketAddr) -> Result<(), EngineError> {
        if id == self.session.config().local_id {
            return Err(EngineError::new(
                "E192",
                "peer id igual ao local",
                "use ids de jogador distintos",
            ));
        }
        self.peers.insert(id, addr);
        self.by_addr.insert(addr, id);
        Ok(())
    }

    pub fn handshaken_peers(&self) -> usize {
        self.hello_peers.len()
    }

    pub fn peer_count(&self) -> usize {
        self.peers.len()
    }

    pub fn session(&self) -> &SessionCore<ProjectSim> {
        &self.session
    }

    pub fn session_mut(&mut self) -> &mut SessionCore<ProjectSim> {
        &mut self.session
    }

    pub fn project(&self) -> &crate::Project {
        self.session.sim().project()
    }

    pub fn project_mut(&mut self) -> &mut crate::Project {
        self.session.sim_mut().project_mut()
    }

    /// Envia Hello (retry reliable) a todos os peers configurados.
    pub fn send_hello(&mut self) -> Result<(), EngineError> {
        let hello = NetMessage::Hello(self.session.config().handshake());
        let bytes = hello.encode();
        for (id, addr) in &self.peers {
            self.transport
                .send(*addr, &bytes, true)
                .map_err(|e| cfg_err("E191", e, format!("peer {id} inalcançável")))?;
        }
        Ok(())
    }

    /// Executa um tick de rede + simulação: coleta frame local, avança sessão,
    /// drena outbox e processa datagramas recebidos.
    pub fn tick(&mut self) -> Result<(), EngineError> {
        if let Some(dht) = self.dht.as_mut() {
            let _ = dht.poll_once();
        }
        self.dht_ticks += 1;
        if self.dht_ticks.is_multiple_of(600)
            && let Some((room, addr, player, ttl, ufrag, pwd, relay_addr)) =
                self.dht_announce.clone()
            && let Some(dht) = self.dht.as_mut()
        {
            dht.announce_full(room, addr, player, ttl, &ufrag, &pwd, relay_addr)
                .map_err(|e| {
                    cfg_err("E190", e, "confira o bootstrap DHT para refresh do an?ncio")
                })?;
        }
        let local_id = self.session.config().local_id;
        let frame = self.session.sim_mut().take_local_frame(local_id);
        self.session
            .tick(vec![(local_id, frame)])
            .map_err(map_session_error)?;
        self.flush_outbox()?;
        self.transport
            .flush_reliable()
            .map_err(|e| cfg_err("E191", e, "confira o socket UDP"))?;
        self.poll_incoming().map(|_| ())
    }

    /// Processa datagramas prontos sem avançar a simulação.
    pub fn poll_incoming(&mut self) -> Result<usize, EngineError> {
        self.transport
            .flush_reliable()
            .map_err(|e| cfg_err("E191", e, "confira o socket UDP"))?;
        let packets = self
            .transport
            .poll()
            .map_err(|e| cfg_err("E191", e, "confira o socket UDP"))?;
        let mut count = 0;
        for packet in packets {
            let msg = NetMessage::decode(&packet.payload).map_err(|e: WireError| {
                EngineError::new(
                    "E192",
                    format!("pacote inválido: {e}"),
                    "descarte/atualize o peer",
                )
            })?;
            let Some(from) = self.by_addr.get(&packet.from).copied() else {
                return Err(EngineError::new(
                    "E192",
                    format!("peer desconhecido {}", packet.from),
                    "adicione o peer com o endereço antes de jogar",
                ));
            };
            if matches!(&msg, NetMessage::Hello(_)) {
                self.hello_peers.insert(from);
            }
            self.session.handle(from, msg).map_err(map_session_error)?;
            count += 1;
        }
        Ok(count)
    }

    fn flush_outbox(&mut self) -> Result<(), EngineError> {
        let messages = self.session.drain_outbox();
        for (to, msg) in messages {
            let Some(addr) = self.peers.get(&to).copied() else {
                return Err(EngineError::new(
                    "E192",
                    format!("sem endereço para peer {to}"),
                    "adicione o peer com add_peer ou use discovery/relay",
                ));
            };
            let bytes = msg.encode();
            self.transport
                .send(addr, &bytes, msg.is_reliable())
                .map_err(|e| cfg_err("E191", e, format!("falha ao enviar para peer {to}")))?;
        }
        Ok(())
    }
}
