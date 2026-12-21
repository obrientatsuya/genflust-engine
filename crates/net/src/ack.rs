//! ACK seletivo e fila reliable por peer (adaptado de pixm-net/ack, ENG-12-06).
//! Sequência u8 com wrap; até 64 pacotes pendentes; retry limitado.

use std::time::{Duration, Instant};

pub const MAX_PENDING: usize = 64;

#[derive(Clone)]
struct Pending {
    sequence: u8,
    data: Vec<u8>,
    sent_at: Instant,
}

pub struct PeerAckState {
    local_seq: u8,
    remote_ack: u8,
    recv_history: u32,
    received_any: bool,
    pending: [Option<Pending>; MAX_PENDING],
    pub retry_interval: Duration,
}

impl PeerAckState {
    pub fn new(retry_interval: Duration) -> Self {
        Self {
            local_seq: 0,
            remote_ack: 0,
            recv_history: 0,
            received_any: false,
            pending: std::array::from_fn(|_| None),
            retry_interval,
        }
    }

    /// Aloca sequência e guarda cópia reliable (payload vazio/oversize é
    /// rejeitado pelo transporte antes).
    pub fn on_send(&mut self, reliable: bool, data: &[u8], now: Instant) -> u8 {
        let seq = self.local_seq;
        self.local_seq = self.local_seq.wrapping_add(1);
        if reliable {
            self.insert_pending(Pending {
                sequence: seq,
                data: data.to_vec(),
                sent_at: now,
            });
        }
        seq
    }

    pub fn on_recv(&mut self, sequence: u8) {
        self.received_any = true;
        let delta = sequence.wrapping_sub(self.remote_ack) as i8;
        if delta > 0 {
            let shift = delta as u32;
            if shift < 32 {
                self.recv_history = self.recv_history.checked_shl(shift).unwrap_or(0);
                self.recv_history |= 1 << (shift - 1);
            } else {
                self.recv_history = 0;
            }
            self.remote_ack = sequence;
        } else if delta < 0 {
            let bit = (-delta - 1) as u32;
            if bit < 32 {
                self.recv_history |= 1 << bit;
            }
        }
    }

    pub fn process_remote_ack(&mut self, ack: u8, ack_bits: u32) {
        self.remove_pending(ack);
        for bit in 0..32u8 {
            if ack_bits & (1 << bit) != 0 {
                let seq = ack.wrapping_sub(bit + 1);
                self.remove_pending(seq);
            }
        }
    }

    pub fn header_ack_fields(&self) -> (bool, u8, u32) {
        (self.received_any, self.remote_ack, self.recv_history)
    }

    /// Pacotes reliable vencidos; reenvia até `MAX_PENDING` e renova `sent_at`.
    pub fn take_expired(&mut self, now: Instant) -> Vec<(u8, Vec<u8>)> {
        let mut out = Vec::new();
        if self.retry_interval.is_zero() {
            for p in self.pending.iter_mut().flatten() {
                out.push((p.sequence, p.data.clone()));
                p.sent_at = now;
            }
            return out;
        }
        for p in self.pending.iter_mut().flatten() {
            if now.saturating_duration_since(p.sent_at) >= self.retry_interval {
                out.push((p.sequence, p.data.clone()));
                p.sent_at = now;
            }
        }
        out
    }

    pub fn pending_len(&self) -> usize {
        self.pending.iter().filter(|s| s.is_some()).count()
    }

    fn insert_pending(&mut self, pending: Pending) {
        for slot in &mut self.pending {
            if slot.is_none() {
                *slot = Some(pending);
                return;
            }
        }
        // Fila cheia: descarta o mais antigo de forma explícita (o transporte
        // reporta overflow; nunca cresce sem limite).
        if let Some(oldest) = self
            .pending
            .iter_mut()
            .filter_map(|s| s.as_mut())
            .min_by_key(|p| p.sent_at)
        {
            *oldest = pending;
        }
    }

    fn remove_pending(&mut self, sequence: u8) {
        for slot in &mut self.pending {
            if slot.as_ref().is_some_and(|p| p.sequence == sequence) {
                *slot = None;
                return;
            }
        }
    }
}
