//! ICE (RFC 8445 subset operacional, ENG-12-09): papéis controlling/controlled,
//! credenciais curtas, checks STUN com MESSAGE-INTEGRITY, checklist ordenada
//! com timers/retries, peer-reflexive, USE-CANDIDATE/nominação regular e
//! fallback relay explícito. Não implementa TURN completo/MESH.

use crate::stun_ice::IceRoleAttr;
use std::net::SocketAddr;
use std::time::Duration;

#[path = "ice_types.rs"]
mod types;
pub use types::*;
#[path = "ice_handle.rs"]
mod handle;
#[path = "ice_ops.rs"]
mod ops;

const CHECK_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Debug)]
pub struct IceAgent {
    pub role: IceRole,
    pub tie_breaker: u64,
    pub local_creds: IceCredentials,
    pub remote_creds: Option<IceCredentials>,
    pub local: Vec<Candidate>,
    pub remote: Vec<Candidate>,
    pub pairs: Vec<CandidatePair>,
    pub selected: Option<CandidatePair>,
    pub checks_sent: u32,
    pub checks_received: u32,
    pub retries: u32,
    pub rejected: u32,
    next_txid: u64,
}

impl IceAgent {
    pub fn new(role: IceRole, local_creds: IceCredentials, tie_breaker: u64) -> Self {
        Self {
            role,
            tie_breaker,
            local_creds,
            remote_creds: None,
            local: Vec::new(),
            remote: Vec::new(),
            pairs: Vec::new(),
            selected: None,
            checks_sent: 0,
            checks_received: 0,
            retries: 0,
            rejected: 0,
            next_txid: 1,
        }
    }

    pub fn local_credentials(&self) -> &IceCredentials {
        &self.local_creds
    }

    pub fn set_remote_credentials(&mut self, creds: IceCredentials) {
        self.remote_creds = Some(creds);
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
                    nominated: false,
                    attempts: 0,
                    last_sent: None,
                    txid: None,
                    nomination_sent: false,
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

    fn next_txid(&mut self) -> [u8; 12] {
        let mut txid = [0u8; 12];
        let mut state = self
            .tie_breaker
            .wrapping_add(self.next_txid.wrapping_mul(0x9e37_79b9_7f4a_7c15))
            ^ 0xcbf2_9ce4_8422_2325;
        for chunk in txid.chunks_mut(4) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            chunk.copy_from_slice(&(state as u32).to_be_bytes());
        }
        self.next_txid = self.next_txid.wrapping_add(1);
        txid
    }

    fn role_attr(&self) -> IceRoleAttr {
        match self.role {
            IceRole::Controlling => IceRoleAttr::Controlling(self.tie_breaker),
            IceRole::Controlled => IceRoleAttr::Controlled(self.tie_breaker),
        }
    }

    fn pair_index(&mut self, addr: SocketAddr) -> usize {
        if let Some(i) = self.pairs.iter().position(|p| p.remote.addr == addr) {
            return i;
        }
        let local = self
            .local
            .first()
            .copied()
            .unwrap_or(Candidate::new(CandidateKind::Host, addr));
        let remote = self
            .remote
            .iter()
            .find(|c| c.addr == addr)
            .copied()
            .unwrap_or(Candidate::new(CandidateKind::PeerReflexive, addr));
        if !self.remote.iter().any(|c| c.addr == addr) {
            self.remote.push(remote);
        }
        self.pairs.push(CandidatePair {
            local,
            remote,
            priority: pair_priority(&local, &remote),
            state: PairState::Waiting,
            nominated: false,
            attempts: 0,
            last_sent: None,
            txid: None,
            nomination_sent: false,
        });
        self.pairs.len() - 1
    }
}

#[cfg(test)]
#[path = "ice_tests.rs"]
mod tests;
