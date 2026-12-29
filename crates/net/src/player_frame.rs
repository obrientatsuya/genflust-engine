//! Frame de input de um jogador para rede/rollback (ENG-12-07/04): teclas
//! seguradas + bordas observadas no tick. Predição repete `held` e zera bordas
//! (não re-dispara `pressed`/`released`).

use crate::rollback_types::{RollbackError, RollbackState};
use crate::wire::MAX_PAYLOAD;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlayerFrame {
    pub held: Vec<String>,
    pub pressed: Vec<String>,
    pub released: Vec<String>,
}

impl PlayerFrame {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for list in [&self.held, &self.pressed, &self.released] {
            out.extend_from_slice(&(list.len() as u16).to_le_bytes());
            for key in list {
                let bytes = key.as_bytes();
                out.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
                out.extend_from_slice(bytes);
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, RollbackError> {
        let mut pos = 0usize;
        let mut lists: Vec<Vec<String>> = Vec::with_capacity(3);
        for _ in 0..3 {
            if pos + 2 > bytes.len() {
                return Err(RollbackError::InvalidInput("frame truncado".into()));
            }
            let count = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as usize;
            pos += 2;
            if count > 256 {
                return Err(RollbackError::InvalidInput("teclas demais no frame".into()));
            }
            let mut list = Vec::with_capacity(count.min(256));
            for _ in 0..count {
                if pos + 2 > bytes.len() {
                    return Err(RollbackError::InvalidInput("string truncada".into()));
                }
                let len = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as usize;
                pos += 2;
                if pos + len > bytes.len() || len > 128 {
                    return Err(RollbackError::InvalidInput("frame inválido".into()));
                }
                list.push(
                    std::str::from_utf8(&bytes[pos..pos + len])
                        .map_err(|_| RollbackError::InvalidInput("utf8 inválido".into()))?
                        .to_string(),
                );
                pos += len;
            }
            lists.push(list);
        }
        if pos != bytes.len() || bytes.len() > MAX_PAYLOAD {
            return Err(RollbackError::InvalidInput("bytes extras no frame".into()));
        }
        let mut it = lists.into_iter();
        Ok(Self {
            held: it.next().unwrap_or_default(),
            pressed: it.next().unwrap_or_default(),
            released: it.next().unwrap_or_default(),
        })
    }

    pub fn predict(previous: Option<&Self>) -> Self {
        match previous {
            Some(prev) => Self {
                held: prev.held.clone(),
                pressed: Vec::new(),
                released: Vec::new(),
            },
            None => Self::default(),
        }
    }
}

impl RollbackState for PlayerFrame {
    type Input = PlayerFrame;

    fn snapshot(&self) -> Vec<u8> {
        self.encode()
    }
    fn restore(bytes: &[u8]) -> Result<Self, String> {
        PlayerFrame::decode(bytes).map_err(|e| e.to_string())
    }
    fn step(&mut self, inputs: &[(u8, Self::Input)]) -> Result<(), String> {
        if let Some((_, first)) = inputs.first() {
            *self = first.clone();
        }
        Ok(())
    }
    fn checksum(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for b in self.encode() {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
        hash
    }
    fn predict(previous: Option<&Self::Input>) -> Self::Input {
        PlayerFrame::predict(previous)
    }
}
