//! Netcode modular do genflust (ENG-12): protocolo versionado, transporte UDP
//! com ACK/retry, rollback genérico, DHT de descoberta, NAT/STUN/hole-punching
//! e sessão P2P com failover/resync. Sem dependências externas no crate.
//!
//! Adaptado/portado do `pixm-net` (autoria do dono) com as lacunas fechadas:
//! DHT real, sessão com failover/resync, checksum integral via estado do jogo.

pub mod ack;
pub mod dht;
pub mod dht_base;
pub mod dht_codec;
pub mod ice;
pub mod nat;
pub mod player_frame;
pub mod rollback;
pub mod rollback_buffer;
pub mod rollback_types;
pub mod rtcp;
pub mod rtp;
pub mod session;
pub mod session_config;
pub mod session_snapshot;
pub mod stun;
pub mod stun_ice;
pub mod transport;
pub mod turn_client;
pub mod turn_server;
pub mod turn_wire;
pub mod wire;
pub mod wire_codec;

pub use dht::{DhtError, DhtNode};
pub use ice::{
    Candidate, CandidateKind, CandidatePair, IceAgent, IceCredentials, IceRole, PacketSocket,
    PairState, connect_mesh,
};
pub use nat::{NatConfig, NatError, NatRoute, RelayServer};
pub use player_frame::PlayerFrame;
pub use rollback::RollbackSession;
pub use rollback_types::{RollbackError, RollbackState};
pub use rtcp::{MediaDatagram, RtcpCompound, RtcpPacket};
pub use rtp::{RtpHeader, RtpPacket};
pub use session::{SessionConfig, SessionCore, SessionError, validate_handshake};
pub use transport::{DatagramTransport, InboundPacket, UdpTransport, relay_peer_addr};
pub use turn_client::{TurnClient, TurnClientConfig};
pub use turn_server::{TurnConfig, TurnServer};
pub use wire::{Handshake, MathBackend, NetMessage, WireError};
