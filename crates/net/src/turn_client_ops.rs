//! Opera??es TURN do cliente (Allocate/Refresh/Permission/Channel/Data).

use super::*;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

impl TurnClient {
    /// Allocate com challenge 401 + long-term auth; devolve XOR-RELAYED-ADDRESS.
    pub fn allocate(
        &mut self,
        socket: &UdpSocket,
        timeout: Duration,
    ) -> Result<SocketAddr, TurnError> {
        let attrs = vec![
            attr_requested_transport_udp(),
            attr_lifetime(self.config.lifetime_secs),
        ];
        let msg = self.request(
            socket,
            ALLOCATE_REQUEST,
            ALLOCATE_SUCCESS,
            ALLOCATE_ERROR,
            &attrs,
            timeout,
        )?;
        let relayed = msg
            .get_xor_addr(ATTR_XOR_RELAYED)
            .ok_or_else(|| TurnError::Protocol("sem XOR-RELAYED-ADDRESS".into()))?;
        self.relayed = Some(relayed);
        self.mapped = msg.get_xor_addr(ATTR_XOR_MAPPED);
        let lifetime = msg
            .get_u32(ATTR_LIFETIME)
            .unwrap_or(self.config.lifetime_secs)
            .max(1);
        self.expires_at = Some(Instant::now() + Duration::from_secs(u64::from(lifetime)));
        Ok(relayed)
    }

    pub fn refresh(
        &mut self,
        socket: &UdpSocket,
        lifetime_secs: u32,
        timeout: Duration,
    ) -> Result<(), TurnError> {
        let attrs = vec![attr_lifetime(lifetime_secs)];
        let msg = self.request(
            socket,
            REFRESH_REQUEST,
            REFRESH_SUCCESS,
            REFRESH_ERROR,
            &attrs,
            timeout,
        )?;
        let granted = msg.get_u32(ATTR_LIFETIME).unwrap_or(lifetime_secs);
        if granted == 0 {
            self.expires_at = None;
        } else {
            self.expires_at = Some(Instant::now() + Duration::from_secs(u64::from(granted)));
        }
        Ok(())
    }

    pub fn create_permission(
        &mut self,
        socket: &UdpSocket,
        peer: SocketAddr,
        timeout: Duration,
    ) -> Result<(), TurnError> {
        let attrs = vec![xor_addr_attr(ATTR_XOR_PEER, peer)];
        let msg = self.request(
            socket,
            CREATE_PERMISSION_REQUEST,
            CREATE_PERMISSION_SUCCESS,
            CREATE_PERMISSION_ERROR,
            &attrs,
            timeout,
        )?;
        let lifetime = msg
            .get_u32(ATTR_LIFETIME)
            .unwrap_or(self.config.lifetime_secs);
        self.permissions.insert(
            peer,
            Instant::now() + Duration::from_secs(u64::from(lifetime.max(1))),
        );
        Ok(())
    }

    pub fn bind_channel(
        &mut self,
        socket: &UdpSocket,
        peer: SocketAddr,
        timeout: Duration,
    ) -> Result<u16, TurnError> {
        if let Some(channel) = self.channels.get(&peer) {
            return Ok(*channel);
        }
        let channel = CHANNEL_DATA_BASE + self.channels.len() as u16;
        if channel > 0x7fff {
            return Err(TurnError::Protocol("sem channel number livre".into()));
        }
        let attrs = vec![
            attr_channel_number(channel),
            xor_addr_attr(ATTR_XOR_PEER, peer),
        ];
        self.request(
            socket,
            CHANNEL_BIND_REQUEST,
            CHANNEL_BIND_SUCCESS,
            CHANNEL_BIND_ERROR,
            &attrs,
            timeout,
        )?;
        self.channels.insert(peer, channel);
        self.peers.insert(channel, peer);
        let expires = Instant::now() + Duration::from_secs(u64::from(self.config.lifetime_secs));
        self.permissions.insert(peer, expires);
        Ok(channel)
    }

    /// Envia payload do jogo via ChannelData (faz bind preguiçoso se preciso).
    pub fn send(
        &mut self,
        socket: &UdpSocket,
        peer: SocketAddr,
        payload: &[u8],
        timeout: Duration,
    ) -> Result<(), TurnError> {
        let channel = self.bind_channel(socket, peer, timeout)?;
        let pkt = encode_channel_data(channel, payload);
        socket
            .send_to(&pkt, self.config.server)
            .map(|_| ())
            .map_err(|e| TurnError::Io(e.to_string()))
    }

    /// Envia via Send Indication (autenticada quando há realm/nonce).
    pub fn send_indication(
        &self,
        socket: &UdpSocket,
        peer: SocketAddr,
        payload: &[u8],
    ) -> Result<(), TurnError> {
        let mut attrs = self.auth_attrs();
        attrs.push(xor_addr_attr(ATTR_XOR_PEER, peer));
        attrs.push(attr_data(payload));
        let txid = txid_from_counter(0x5151_0001 ^ u64::from(peer.port()));
        let key = self.key();
        let pkt = TurnMessage::encode(SEND_INDICATION, txid, &attrs, key.as_ref().map(|k| &k[..]));
        socket
            .send_to(&pkt, self.config.server)
            .map(|_| ())
            .map_err(|e| TurnError::Io(e.to_string()))
    }

    /// Decodifica ChannelData/Data Indication vindo do servidor TURN.
    pub fn decode_from_server(&self, buf: &[u8]) -> Option<(SocketAddr, Vec<u8>)> {
        if buf.first().is_some_and(|b| (0x40..=0x7f).contains(b)) {
            let (channel, data) = parse_channel_data(buf).ok()?;
            let peer = self.peers.get(&channel).copied()?;
            return Some((peer, data));
        }
        let msg = TurnMessage::decode(buf, None).ok()?;
        if msg.msg_type != DATA_INDICATION {
            return None;
        }
        let peer = msg.get_xor_addr(ATTR_XOR_PEER)?;
        let data = msg.get(ATTR_DATA)?.to_vec();
        Some((peer, data))
    }

    pub fn refresh_if_needed(
        &mut self,
        socket: &UdpSocket,
        timeout: Duration,
    ) -> Result<bool, TurnError> {
        if !self.needs_refresh(Instant::now()) {
            return Ok(false);
        }
        let lifetime = self.config.lifetime_secs.max(1);
        self.refresh(socket, lifetime, timeout)?;
        Ok(true)
    }
}
