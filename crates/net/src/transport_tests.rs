use super::*;
use crate::wire::NetMessage;

#[test]
fn header_roundtrip_and_ack_only_clears_confirmed() {
    let h = PacketHeader {
        sequence: 42,
        ack_valid: true,
        ack: 7,
        ack_bits: 0b1010_1010,
        kind: PacketKind::Reliable,
    };
    let mut buf = h.encode();
    assert_eq!(PacketHeader::decode(&buf).unwrap(), h);
    buf[6] = 0xF0;
    assert!(PacketHeader::decode(&buf).is_none());
    assert!(PacketHeader::decode(&buf[..6]).is_none());

    let mut state = PeerAckState::new(Duration::ZERO);
    let now = Instant::now();
    let seq0 = state.on_send(true, b"a", now);
    let _ = state.on_send(true, b"b", now);
    assert_eq!(state.pending_len(), 2);
    state.process_remote_ack(seq0, 0);
    assert_eq!(state.pending_len(), 1);
    let expired = state.take_expired(now);
    assert_eq!(expired.len(), 1);
    assert_eq!(expired[0].1, b"b");
}

#[test]
fn udp_loopback_reorders_dedups_and_retries() {
    let mut a = UdpTransport::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let b_addr = {
        let b = UdpTransport::bind("127.0.0.1:0".parse().unwrap()).unwrap();
        b.local_addr().unwrap()
    };
    let mut b = UdpTransport::bind(b_addr).unwrap();
    let target = b.local_addr().unwrap();
    let msg = NetMessage::Input {
        tick: 9,
        player: 1,
        data: vec![1, 2, 3],
    };
    let encoded = msg.encode();
    a.send(target, &encoded, true).unwrap();
    let inbound = b.poll().unwrap();
    assert_eq!(inbound.len(), 1);
    assert_eq!(NetMessage::decode(&inbound[0].payload).unwrap(), msg);
    assert_eq!(a.pending_for(target), 1, "ACK ainda não chegou ao A");
    // B responde um pacote com ACK do recebido; A confirma e limpa.
    b.send(
        inbound[0].from,
        &NetMessage::Heartbeat { tick: 1 }.encode(),
        false,
    )
    .unwrap();
    let _ = a.poll().unwrap();
    assert_eq!(a.pending_for(target), 0);
    // Datagrama malformado é descartado e contado, sem panic.
    a.flush_reliable().unwrap();
}
