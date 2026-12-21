use super::*;

#[test]
fn candidate_priorities_and_pair_order_are_stable() {
    let host: SocketAddr = "127.0.0.1:1000".parse().unwrap();
    let srflx: SocketAddr = "203.0.113.5:2000".parse().unwrap();
    let relay: SocketAddr = "203.0.113.9:3000".parse().unwrap();
    let h = Candidate::new(CandidateKind::Host, host);
    let s = Candidate::new(CandidateKind::ServerReflexive, srflx);
    let r = Candidate::new(CandidateKind::Relay, relay);
    assert!(h.priority(1, 65535) > s.priority(1, 65535));
    assert!(s.priority(1, 65535) > r.priority(1, 65535));
    let mut agent = IceAgent::new(IceRole::Controlling, IceCredentials::from_seed(b"test"), 7);
    agent.add_local(CandidateKind::Host, host);
    agent.add_remote(CandidateKind::Relay, relay);
    agent.add_remote(CandidateKind::ServerReflexive, srflx);
    let pairs = agent.ordered_pairs();
    assert_eq!(pairs[0].remote.addr, srflx);
    assert_eq!(pairs[1].remote.addr, relay);
    assert_eq!(pairs[0].state, PairState::Waiting);
    assert_eq!(agent.ordered_remote_addrs(), vec![srflx, relay]);
}

#[test]
fn stun_ice_message_integrity_and_attributes_roundtrip() {
    use crate::stun_ice::{ATTR_ICE_CONTROLLING, BINDING_REQUEST, IceMessage, IceRoleAttr};
    let txid = [9u8; 12];
    let pkt = IceMessage::binding_request(
        txid,
        "remote:local",
        1234,
        IceRoleAttr::Controlling(77),
        true,
        "secret",
    )
    .unwrap();
    let decoded = IceMessage::decode(&pkt, Some("secret")).unwrap();
    assert_eq!(decoded.msg_type, BINDING_REQUEST);
    assert_eq!(decoded.username.as_deref(), Some("remote:local"));
    assert_eq!(decoded.priority, Some(1234));
    assert_eq!(decoded.role, Some(IceRoleAttr::Controlling(77)));
    assert!(decoded.use_candidate);
    assert!(decoded.integrity);
    assert!(IceMessage::decode(&pkt, Some("wrong")).is_err());
    let mut tampered = pkt.clone();
    let pos = tampered
        .windows(2)
        .position(|w| w == 0x0025u16.to_be_bytes())
        .unwrap();
    tampered[pos + 4] ^= 1;
    assert!(IceMessage::decode(&tampered, Some("secret")).is_err());
    assert_eq!(ATTR_ICE_CONTROLLING, 0x802a);
}
