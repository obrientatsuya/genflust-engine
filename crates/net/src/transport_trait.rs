use super::*;

impl DatagramTransport for UdpTransport {
    fn local_addr(&self) -> io::Result<SocketAddr> {
        UdpTransport::local_addr(self)
    }
    fn send(&mut self, peer: SocketAddr, payload: &[u8], reliable: bool) -> io::Result<()> {
        UdpTransport::send(self, peer, payload, reliable)
    }
    fn poll(&mut self) -> io::Result<Vec<InboundPacket>> {
        UdpTransport::poll(self)
    }
    fn flush_reliable(&mut self) -> io::Result<()> {
        UdpTransport::flush_reliable(self)
    }
}
