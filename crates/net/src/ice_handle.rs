//! Processamento de STUN Binding request/success/error no ICE (ENG-12-09).

use super::*;
use crate::nat::NatError;
use crate::stun_ice::{BINDING_ERROR, BINDING_REQUEST, BINDING_SUCCESS, IceMessage, IceRoleAttr};

impl IceAgent {
    pub(super) fn handle_packet(
        &mut self,
        socket: &dyn PacketSocket,
        buf: &[u8],
        from: SocketAddr,
        remote_creds: &IceCredentials,
    ) -> Result<bool, NatError> {
        if buf.len() < 20 {
            self.rejected += 1;
            return Ok(false);
        }
        let msg_type = u16::from_be_bytes([buf[0], buf[1]]);
        let key = match msg_type {
            BINDING_REQUEST => self.local_creds.pwd.clone(),
            BINDING_SUCCESS | BINDING_ERROR => remote_creds.pwd.clone(),
            _ => {
                self.rejected += 1;
                return Ok(false);
            }
        };
        let msg = match IceMessage::decode(buf, Some(&key)) {
            Ok(m) => m,
            Err(_) => {
                self.rejected += 1;
                if msg_type == BINDING_REQUEST && buf.len() >= 20 {
                    let mut txid = [0u8; 12];
                    txid.copy_from_slice(&buf[8..20]);
                    if let Ok(err) = IceMessage::binding_error(
                        txid,
                        401,
                        "Unauthorized",
                        Some(&self.local_creds.pwd),
                    ) {
                        let _ = socket.send_to(&err, from);
                    }
                }
                return Ok(false);
            }
        };
        match msg.msg_type {
            BINDING_REQUEST => self.on_request(socket, msg, from),
            BINDING_SUCCESS => self.on_success(msg, from),
            BINDING_ERROR => {
                if let Some(i) = self.pairs.iter().position(|p| p.txid == Some(msg.txid)) {
                    self.pairs[i].state = PairState::Failed;
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    pub(super) fn on_request(
        &mut self,
        socket: &dyn PacketSocket,
        msg: IceMessage,
        from: SocketAddr,
    ) -> Result<bool, NatError> {
        let role_ok = matches!(
            (self.role, msg.role),
            (IceRole::Controlling, Some(IceRoleAttr::Controlled(_)))
                | (IceRole::Controlled, Some(IceRoleAttr::Controlling(_)))
        );
        let username_ok = msg.username.as_deref().is_some_and(|u| {
            let mut parts = u.split(':');
            let first = parts.next().unwrap_or("");
            let second = parts.next().unwrap_or("");
            parts.next().is_none()
                && first == self.local_creds.ufrag
                && self
                    .remote_creds
                    .as_ref()
                    .is_some_and(|c| c.ufrag == second)
        });
        if !role_ok || !username_ok {
            let code = if !role_ok { 487 } else { 401 };
            if let Ok(err) = IceMessage::binding_error(
                msg.txid,
                code,
                if !role_ok {
                    "Role Conflict"
                } else {
                    "Unauthorized"
                },
                Some(&self.local_creds.pwd),
            ) {
                let _ = socket.send_to(&err, from);
            }
            self.rejected += 1;
            return Ok(false);
        }
        self.checks_received += 1;
        let priority = msg.priority.unwrap_or(1);
        let kind = if self.remote.iter().any(|c| c.addr == from) {
            CandidateKind::Host
        } else {
            CandidateKind::PeerReflexive
        };
        if !self.remote.iter().any(|c| c.addr == from) {
            self.remote.push(Candidate { kind, addr: from });
        }
        let idx = self.pair_index(from);
        if self.pairs[idx].remote.kind == CandidateKind::Host
            && kind == CandidateKind::PeerReflexive
        {
            self.pairs[idx].remote.kind = CandidateKind::PeerReflexive;
        }
        let _ = priority;
        self.pairs[idx].state = PairState::Succeeded;
        if msg.use_candidate {
            self.pairs[idx].nominated = true;
            if self.role == IceRole::Controlled {
                self.selected = Some(self.pairs[idx]);
            }
        }
        let success = IceMessage::binding_success(
            msg.txid,
            from,
            Some(self.role_attr()),
            &self.local_creds.pwd,
        )
        .map_err(NatError::Stun)?;
        socket
            .send_to(&success, from)
            .map_err(|e| NatError::Io(e.to_string()))?;
        Ok(self.selected.is_some())
    }

    pub(super) fn on_success(
        &mut self,
        msg: IceMessage,
        from: SocketAddr,
    ) -> Result<bool, NatError> {
        let Some(i) = self.pairs.iter().position(|p| p.txid == Some(msg.txid)) else {
            return Ok(false);
        };
        self.checks_received += 1;
        // XOR-MAPPED-ADDRESS ? o endere?o observado do requisitante (nosso
        // candidato local); o peer remoto ? a origem `from` da resposta.
        self.pairs[i].remote.addr = from;
        self.pairs[i].state = PairState::Succeeded;
        self.pairs[i].last_sent = None;
        if self.pairs[i].nomination_sent && self.role == IceRole::Controlling {
            self.pairs[i].nominated = true;
            self.selected = Some(self.pairs[i]);
            return Ok(true);
        }
        self.pairs[i].txid = None;
        Ok(false)
    }
}
