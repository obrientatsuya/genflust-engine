//! Protocolo de rede versionado do genflust (ENG-12-06): tipos e constantes.
//! O codec binário determinístico fica em `wire_codec`.

/// Versão do protocolo de fio. Divergência é rejeitada no handshake.
pub const PROTOCOL_VERSION: u32 = 1;
/// Maior payload aceito por datagrama (cabe no header UDP de 7 bytes).
pub const MAX_PAYLOAD: usize = 1200;
/// Maior snapshot completo aceito no resync (bytes).
pub const MAX_SNAPSHOT_BYTES: usize = 256 * 1024;
/// Maior chunk de snapshot por mensagem.
pub const MAX_CHUNK_BYTES: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathBackend {
    Q16_16 = 1,
    Q32_32 = 2,
}

impl MathBackend {
    pub fn current() -> Self {
        if cfg!(feature = "q32") {
            Self::Q32_32
        } else {
            Self::Q16_16
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handshake {
    pub version: u32,
    pub room_id: [u8; 32],
    pub player: u8,
    pub seed: u64,
    pub players: u8,
    pub code_hash: u64,
    pub assets_hash: u64,
    pub math_backend: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetMessage {
    Hello(Handshake),
    Welcome {
        coordinator: u8,
        tick: u64,
        token: u32,
    },
    Input {
        tick: u64,
        player: u8,
        data: Vec<u8>,
    },
    Checksum {
        tick: u64,
        hash: u64,
    },
    Heartbeat {
        tick: u64,
    },
    ResyncRequest {
        tick: u64,
    },
    SnapshotChunk {
        snapshot_id: u32,
        seq: u16,
        total: u16,
        tick: u64,
        expected_hash: u64,
        bytes: Vec<u8>,
    },
    SnapshotAck {
        snapshot_id: u32,
        tick: u64,
        hash: u64,
    },
    Takeover {
        from_tick: u64,
        state_hash: u64,
        token: u32,
        coordinator: u8,
        shadow: u8,
    },
    Ping {
        t1_us: u64,
    },
    Pong {
        t1_us: u64,
        t2_us: u64,
        t3_us: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    Truncated,
    BadTag(u8),
    BadVersion(u32),
    TooLarge,
}

impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for WireError {}

impl NetMessage {
    pub fn is_reliable(&self) -> bool {
        matches!(
            self,
            Self::Hello(_)
                | Self::Welcome { .. }
                | Self::Input { .. }
                | Self::SnapshotChunk { .. }
                | Self::SnapshotAck { .. }
                | Self::Takeover { .. }
                | Self::ResyncRequest { .. }
        )
    }
}
