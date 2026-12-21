//! Contrato de simulação para rollback (5 métodos, R2).

pub trait RollbackState: Sized {
    type Input: Clone + PartialEq;

    fn snapshot(&self) -> Vec<u8>;
    fn restore(bytes: &[u8]) -> Result<Self, String>;
    fn step(&mut self, inputs: &[(u8, Self::Input)]) -> Result<(), String>;
    fn checksum(&self) -> u64;
    fn predict(previous: Option<&Self::Input>) -> Self::Input;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RollbackError {
    Snapshot(String),
    Horizon { tick: u64 },
    InvalidInput(String),
}

impl std::fmt::Display for RollbackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for RollbackError {}
