//! Extens?o TURN do `UdpTransport` (ENG-12-09).

use super::*;
use crate::turn_client::TurnClient;

impl UdpTransport {
    /// Transporta o socket do jogo via relay UDP expl?cito (registra token).
    pub fn from_socket_relay(
        socket: UdpSocket,
        server: SocketAddr,
        local_token: u32,
    ) -> io::Result<Self> {
        let mut reg = Vec::from(&RELAY_REG[..]);
        reg.extend_from_slice(&local_token.to_le_bytes());
        socket.send_to(&reg, server)?;
        let mut transport = Self::from_socket(socket);
        transport.relay = Some(RelayLink { server });
        Ok(transport)
    }

    /// Transporta o socket do jogo via aloca??o TURN (ChannelData).
    pub fn from_socket_turn(socket: UdpSocket, turn: TurnClient) -> Self {
        let mut transport = Self::from_socket(socket);
        transport.turn = Some(turn);
        transport
    }

    pub(super) fn send_logical(&mut self, peer: SocketAddr, packet: &[u8]) -> io::Result<()> {
        if let Some(turn) = &mut self.turn {
            turn.send(&self.socket, peer, packet, TURN_IO_TIMEOUT)
                .map_err(|e| io::Error::other(e.to_string()))?;
            return Ok(());
        }
        if let Some(relay) = &self.relay
            && peer.ip().is_unspecified()
        {
            let dest = u32::from(peer.port());
            let mut out = Vec::with_capacity(11 + packet.len());
            out.extend_from_slice(RELAY_DATA);
            out.extend_from_slice(&dest.to_le_bytes());
            out.extend_from_slice(packet);
            self.socket.send_to(&out, relay.server)?;
            return Ok(());
        }
        self.socket.send_to(packet, peer)?;
        Ok(())
    }
}
