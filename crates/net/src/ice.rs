//! ICE-lite (ENG-12-09): candidatos host/server-reflexive/relay, prioridade
//! determinística, pares ordenados, connectivity checks simultâneos via
//! `punch_peers` e seleção explícita do par (sem MESSAGE-INTEGRITY/TURN full).

use std::net::{SocketAddr, UdpSocket};

use crate::nat::{NatConfig, NatError, NatRoute, punch_peers};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CandidateKind {
    Host,
    ServerReflexive,
    Relay,
}

impl CandidateKind {
    fn type_preference(self) -> u32 {
        match self {
            Self::Host => 126,
            Self::ServerReflexive => 100,
            Self::Relay => 0,
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::Host => 0,
            Self::ServerReflexive => 1,
            Self::Relay => 2,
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
    Succeeded,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidatePair {
    pub local: Candidate,
    pub remote: Candidate,
    pub priority: u64,
    pub state: PairState,
}

fn pair_priority(local: &Candidate, remote: &Candidate) -> u64 {
    let g = u64::from(local.priority(1, 65535));
    let d = u64::from(remote.priority(1, 65535));
    (g.min(d) << 32) | g.max(d)
}

#[derive(Debug, Default)]
pub struct IceAgent {
    pub local: Vec<Candidate>,
    pub remote: Vec<Candidate>,
    pub pairs: Vec<CandidatePair>,
    pub selected: Option<CandidatePair>,
}

impl IceAgent {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_local(&mut self, kind: CandidateKind, addr: SocketAddr) {
        if !self.local.iter().any(|c| c.addr == addr) {
            self.local.push(Candidate::new(kind, addr));
        }
    }

    pub fn add_remote(&mut self, kind: CandidateKind, addr: SocketAddr) {
        if !self.remote.iter().any(|c| c.addr == addr) {
            self.remote.push(Candidate::new(kind, addr));
        }
    }

    /// Reconstrói pares ordenados por prioridade ICE (maior primeiro; empate
    /// estável por kind/endereço).
    pub fn ordered_pairs(&mut self) -> Vec<CandidatePair> {
        let mut pairs = Vec::new();
        let mut locals = self.local.clone();
        locals.sort_by_key(|c| (c.kind.rank(), c.addr.to_string()));
        let mut remotes = self.remote.clone();
        remotes.sort_by_key(|c| (c.kind.rank(), c.addr.to_string()));
        for local in &locals {
            for remote in &remotes {
                pairs.push(CandidatePair {
                    local: *local,
                    remote: *remote,
                    priority: pair_priority(local, remote),
                    state: PairState::Waiting,
                });
            }
        }
        pairs.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.remote.kind.rank().cmp(&b.remote.kind.rank()))
                .then_with(|| a.remote.addr.to_string().cmp(&b.remote.addr.to_string()))
        });
        self.pairs = pairs.clone();
        pairs
    }

    pub fn ordered_remote_addrs(&self) -> Vec<SocketAddr> {
        let mut remotes = self.remote.clone();
        remotes.sort_by_key(|c| (c.kind.rank(), c.addr.to_string()));
        let mut out = Vec::new();
        for c in remotes {
            if !out.contains(&c.addr) {
                out.push(c.addr);
            }
        }
        out
    }

    /// Executa connectivity checks simultâneos nos candidatos remotos em
    /// ordem de prioridade; grava estado dos pares e seleciona Direct ou Relay.
    pub fn connect(
        &mut self,
        socket: &UdpSocket,
        token: u32,
        config: &NatConfig,
    ) -> Result<NatRoute, NatError> {
        if self.local.is_empty() {
            self.add_local(
                CandidateKind::Host,
                socket
                    .local_addr()
                    .map_err(|e| NatError::Io(e.to_string()))?,
            );
        }
        let pairs = self.ordered_pairs();
        if pairs.is_empty() {
            return Err(NatError::NoRoute);
        }
        let peers: Vec<(u8, SocketAddr)> = pairs
            .iter()
            .enumerate()
            .map(|(i, p)| (i as u8, p.remote.addr))
            .collect();
        let result = punch_peers(socket, &peers, token, config);
        let routes = match result {
            Ok(r) => r,
            Err(e) => {
                for pair in &mut self.pairs {
                    pair.state = PairState::Failed;
                }
                return Err(e);
            }
        };
        if self.pairs.len() > 255 {
            return Err(NatError::NoRoute);
        }
        let mut chosen_direct: Option<(NatRoute, usize)> = None;
        let mut chosen_relay: Option<(NatRoute, usize)> = None;
        for i in 0..self.pairs.len() {
            let remote_addr = self.pairs[i].remote.addr;
            let route = routes.get(&(i as u8)).copied();
            let state = match route {
                Some(NatRoute::Direct(addr)) => {
                    if addr == remote_addr {
                        chosen_direct.get_or_insert((NatRoute::Direct(addr), i));
                        PairState::Succeeded
                    } else {
                        PairState::Failed
                    }
                }
                Some(NatRoute::Relay(relay)) => {
                    if config.relay == Some(relay) {
                        chosen_relay.get_or_insert((NatRoute::Relay(relay), i));
                        PairState::Succeeded
                    } else {
                        PairState::Failed
                    }
                }
                None => PairState::Failed,
            };
            self.pairs[i].state = state;
        }
        let Some((route, idx)) = chosen_direct.or(chosen_relay) else {
            return Err(NatError::NoRoute);
        };
        self.selected = self.pairs.get(idx).copied();
        Ok(route)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_priorities_and_pair_order_are_stable() {
        let host: SocketAddr = "127.0.0.1:1000".parse().unwrap();
        let srflx: SocketAddr = "203.0.113.5:2000".parse().unwrap();
        let relay: SocketAddr = "203.0.113.9:3000".parse().unwrap();
        let h = Candidate::new(CandidateKind::Host, host);
        let s = Candidate::new(CandidateKind::ServerReflexive, srflx);
        let r = Candidate::new(CandidateKind::Relay, relay);
        assert!(h.priority(1, 65535) > s.priority(1, 65535));
        assert!(s.priority(1, 65535) > r.priority(1, 65535));
        let mut agent = IceAgent::new();
        agent.add_local(CandidateKind::Host, host);
        agent.add_remote(CandidateKind::Relay, relay);
        agent.add_remote(CandidateKind::ServerReflexive, srflx);
        let pairs = agent.ordered_pairs();
        assert_eq!(pairs[0].remote.addr, srflx);
        assert_eq!(pairs[1].remote.addr, relay);
        assert_eq!(pairs[0].state, PairState::Waiting);
        let order = agent.ordered_remote_addrs();
        assert_eq!(order, vec![srflx, relay]);
    }
}
