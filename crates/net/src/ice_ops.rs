//! Envio de checks e loop de conectividade ICE (ENG-12-09).

use std::io;
use std::time::Instant;

use super::*;
use crate::nat::{NatConfig, NatError, NatRoute, RELAY_REG};
use crate::stun_ice::IceMessage;

impl IceAgent {
    pub(super) fn send_request(
        &mut self,
        socket: &dyn PacketSocket,
        idx: usize,
        use_candidate: bool,
    ) -> Result<(), NatError> {
        let Some(remote_creds) = self.remote_creds.clone() else {
            return Err(NatError::Credentials);
        };
        let txid = self.next_txid();
        let pair = self.pairs[idx];
        let username = format!("{}:{}", remote_creds.ufrag, self.local_creds.ufrag);
        let priority = pair.local.priority(1, 65535);
        let role = self.role_attr();
        let pkt = IceMessage::binding_request(
            txid,
            &username,
            priority,
            role,
            use_candidate,
            &remote_creds.pwd,
        )
        .map_err(NatError::Stun)?;
        socket
            .send_to(&pkt, pair.remote.addr)
            .map_err(|e| NatError::Io(e.to_string()))?;
        let now = Instant::now();
        let p = &mut self.pairs[idx];
        p.attempts = p.attempts.saturating_add(1);
        p.last_sent = Some(now);
        p.txid = Some(txid);
        if use_candidate {
            p.nomination_sent = true;
        } else {
            p.state = PairState::InProgress;
        }
        self.checks_sent += 1;
        Ok(())
    }

    pub(super) fn ensure_pairs(&mut self, socket: &dyn PacketSocket) -> Result<(), NatError> {
        if self.local.is_empty() {
            self.add_local(
                CandidateKind::Host,
                socket
                    .local_addr()
                    .map_err(|e| NatError::Io(e.to_string()))?,
            );
        }
        if self.pairs.is_empty() {
            self.ordered_pairs();
        }
        if self.pairs.is_empty() {
            return Err(NatError::NoRoute);
        }
        Ok(())
    }

    /// Avança timers/retries/checklist e nominação no instante `now`.
    pub(super) fn step_checks(
        &mut self,
        socket: &dyn PacketSocket,
        now: Instant,
        max_attempts: u8,
    ) -> Result<(), NatError> {
        for idx in 0..self.pairs.len() {
            let p = self.pairs[idx];
            if p.state == PairState::Failed || p.nominated {
                continue;
            }
            if p.state == PairState::Succeeded {
                if self.role == IceRole::Controlling && !p.nomination_sent {
                    self.send_request(socket, idx, true)?;
                } else if p.nomination_sent
                    && p.attempts < max_attempts
                    && p.last_sent
                        .is_some_and(|t| now.duration_since(t) >= CHECK_INTERVAL)
                {
                    self.retries += 1;
                    self.send_request(socket, idx, true)?;
                }
                continue;
            }
            let due = p
                .last_sent
                .is_none_or(|t| now.duration_since(t) >= CHECK_INTERVAL);
            if !due {
                continue;
            }
            if p.attempts >= max_attempts {
                self.pairs[idx].state = PairState::Failed;
                continue;
            }
            if p.attempts > 0 {
                self.retries += 1;
            }
            self.send_request(socket, idx, false)?;
        }
        Ok(())
    }

    pub(super) fn relay_route(
        &mut self,
        socket: &dyn PacketSocket,
        token: u32,
        config: &NatConfig,
    ) -> Result<NatRoute, NatError> {
        let Some(relay) = config.relay else {
            return Err(NatError::NoRoute);
        };
        let mut reg = Vec::from(&RELAY_REG[..]);
        reg.extend_from_slice(&token.to_le_bytes());
        socket
            .send_to(&reg, relay)
            .map_err(|e| NatError::Io(e.to_string()))?;
        let local = self.local.first().copied().unwrap_or(Candidate::new(
            CandidateKind::Host,
            socket
                .local_addr()
                .map_err(|e| NatError::Io(e.to_string()))?,
        ));
        let remote = Candidate::new(CandidateKind::Relay, relay);
        self.selected = Some(CandidatePair {
            local,
            remote,
            priority: pair_priority(&local, &remote),
            state: PairState::Succeeded,
            nominated: true,
            attempts: 0,
            last_sent: None,
            txid: None,
            nomination_sent: true,
        });
        Ok(NatRoute::Relay(relay))
    }

    pub fn connect(
        &mut self,
        socket: &dyn PacketSocket,
        token: u32,
        config: &NatConfig,
    ) -> Result<NatRoute, NatError> {
        let remote_creds = self.remote_creds.clone().ok_or(NatError::Credentials)?;
        self.ensure_pairs(socket)?;
        let deadline = Instant::now() + config.probe_timeout;
        let max_attempts = config.punch_attempts.clamp(1, 4) as u8;
        let mut buf = [0u8; 1500];
        loop {
            let now = Instant::now();
            self.step_checks(socket, now, max_attempts)?;
            if let Some(sel) = self.selected
                && sel.nominated
            {
                return Ok(NatRoute::Direct(sel.remote.addr));
            }
            if now >= deadline {
                break;
            }
            match socket.recv_from(&mut buf) {
                Ok((len, from)) => {
                    if self.handle_packet(socket, &buf[..len], from, &remote_creds)?
                        && let Some(sel) = self.selected
                    {
                        return Ok(NatRoute::Direct(sel.remote.addr));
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
                    std::thread::yield_now();
                }
                Err(e) => return Err(NatError::Io(e.to_string())),
            }
        }
        self.relay_route(socket, token, config)
    }
}
