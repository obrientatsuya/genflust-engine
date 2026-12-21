use std::collections::{BTreeMap, BTreeSet};
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use net::dht::DhtNode;
use net::dht_codec::{DhtMessage, sign_record};
use net::ice::{CandidateKind, IceAgent, PairState};
use net::nat::{NatConfig, NatRoute, RelayServer, answer_punch, punch_or_relay, send_via_relay};
use net::nat::{PONG_MAGIC, PUNCH_MAGIC, pong_for};
use net::rollback::{PlayerFrame, RollbackError, RollbackSession, RollbackState};
use net::session::{SessionConfig, SessionCore, validate_handshake};
use net::stun::{StunError, build_binding_response, parse_binding_response, stun_discover};
use net::wire::{Handshake, MAX_PAYLOAD, NetMessage, PROTOCOL_VERSION};

#[derive(Debug, Clone, PartialEq, Eq)]
struct DummySim {
    held: BTreeMap<u8, Vec<String>>,
    score: u64,
    ticks: u64,
}

impl DummySim {
    fn new(seed: u64) -> Self {
        Self {
            held: BTreeMap::new(),
            score: seed,
            ticks: 0,
        }
    }
}

impl RollbackState for DummySim {
    type Input = PlayerFrame;

    fn snapshot(&self) -> Vec<u8> {
        let mut out = format!("{};{};", self.score, self.ticks);
        for (player, keys) in &self.held {
            out.push_str(&format!("{player}={};", keys.join(",")));
        }
        out.into_bytes()
    }

    fn restore(bytes: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes).map_err(|_| "utf8".to_string())?;
        let mut parts = text.split(';');
        let score = parts.next().ok_or("score")?.parse().map_err(|_| "score")?;
        let ticks = parts.next().ok_or("ticks")?.parse().map_err(|_| "ticks")?;
        let mut held = BTreeMap::new();
        for part in parts {
            if part.is_empty() {
                continue;
            }
            let (p, keys) = part.split_once('=').ok_or("held")?;
            let player = p.parse().map_err(|_| "player")?;
            let list = if keys.is_empty() {
                Vec::new()
            } else {
                keys.split(',').map(str::to_string).collect()
            };
            held.insert(player, list);
        }
        Ok(Self { held, score, ticks })
    }

    fn step(&mut self, inputs: &[(u8, PlayerFrame)]) -> Result<(), String> {
        for (player, frame) in inputs {
            self.held.insert(*player, frame.held.clone());
            self.score = self
                .score
                .wrapping_mul(31)
                .wrapping_add(frame.held.len() as u64 + u64::from(*player));
        }
        self.ticks += 1;
        Ok(())
    }

    fn checksum(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for b in self.snapshot() {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
        hash
    }

    fn predict(previous: Option<&PlayerFrame>) -> PlayerFrame {
        PlayerFrame::predict(previous)
    }
}

fn frame(keys: &[&str]) -> PlayerFrame {
    PlayerFrame {
        held: keys.iter().map(|s| s.to_string()).collect(),
        pressed: Vec::new(),
        released: Vec::new(),
    }
}

#[test]
fn rollback_corrects_late_misprediction_and_respects_window() {
    let mut session = RollbackSession::new(DummySim::new(0), 2, 4);
    session.advance(vec![(0, frame(&["a"]))]).unwrap();
    let before = session.checksum();
    session.advance(vec![(0, frame(&["a", "b"]))]).unwrap();
    assert_ne!(session.checksum(), before);
    // Input real do player 1 no tick 0 (antes previsto vazio) chega atrasado.
    session.receive_remote_input(1, 0, frame(&["x"]));
    assert_eq!(session.process_rollbacks().unwrap(), 2);
    assert_eq!(session.rollback_count, 1);
    let corrected = session.checksum();
    // Mesmo histórico aplicado desde o início tem o mesmo checksum final.
    let mut reference = DummySim::new(0);
    session.resync_from(2, &reference.snapshot()).unwrap();
    let _ = &mut reference;
    let mut fresh = RollbackSession::new(DummySim::new(0), 2, 4);
    fresh
        .advance(vec![(0, frame(&["a"])), (1, frame(&["x"]))])
        .unwrap();
    fresh.advance(vec![(0, frame(&["a", "b"]))]).unwrap();
    assert_eq!(fresh.checksum(), corrected);

    // Janela estourada vira erro explícito de horizonte.
    for _ in 0..8 {
        session.advance(vec![(0, frame(&["a"]))]).unwrap();
    }
    session.receive_remote_input(1, 0, frame(&["z"]));
    assert!(matches!(
        session.process_rollbacks(),
        Err(RollbackError::Horizon { .. })
    ));
}

#[test]
fn stun_roundtrip_and_malformed_rejection() {
    let txid = [7u8; 12];
    let mapped: SocketAddr = "203.0.113.9:45678".parse().unwrap();
    let response = build_binding_response(&txid, mapped);
    assert_eq!(parse_binding_response(&response, &txid).unwrap(), mapped);
    assert_eq!(
        parse_binding_response(&[0u8; 4], &txid),
        Err(StunError::Malformed)
    );
    assert_eq!(
        parse_binding_response(&response, &[8u8; 12]),
        Err(StunError::WrongTransaction)
    );

    let server = UdpSocket::bind("127.0.0.1:0").unwrap();
    let server_addr = server.local_addr().unwrap();
    let reply = response.clone();
    let handle = std::thread::spawn(move || {
        let mut buf = [0u8; 64];
        let (_, from) = server.recv_from(&mut buf).unwrap();
        server.send_to(&reply, from).unwrap();
    });
    let client = UdpSocket::bind("127.0.0.1:0").unwrap();
    client.set_nonblocking(true).unwrap();
    let got = stun_discover(&client, server_addr, txid, Duration::from_secs(1)).unwrap();
    handle.join().unwrap();
    assert_eq!(got, mapped);
}

#[test]
fn hole_punch_and_relay_fallback_work() {
    let a = UdpSocket::bind("127.0.0.1:0").unwrap();
    let b = UdpSocket::bind("127.0.0.1:0").unwrap();
    a.set_nonblocking(true).unwrap();
    b.set_nonblocking(true).unwrap();
    let b_addr = b.local_addr().unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_b = stop.clone();
    let responder = std::thread::spawn(move || {
        let mut buf = [0u8; 64];
        while !stop_b.load(std::sync::atomic::Ordering::Relaxed) {
            if let Ok((len, from)) = b.recv_from(&mut buf) {
                let _ = answer_punch(&b, from, &buf[..len]);
            }
        }
    });
    let config = NatConfig {
        stun_servers: vec![],
        relay: None,
        punch_attempts: 2,
        probe_timeout: Duration::from_millis(200),
    };
    let route = punch_or_relay(&a, &[b_addr], 0xA1B2C3D4, &config).unwrap();
    assert_eq!(route, NatRoute::Direct(b_addr));
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    responder.join().unwrap();

    // Sem rota direta e sem relay = erro explícito (nunca fallback silencioso).
    let lonely = UdpSocket::bind("127.0.0.1:0").unwrap();
    lonely.set_nonblocking(true).unwrap();
    let blocked = NatConfig {
        relay: None,
        punch_attempts: 1,
        probe_timeout: Duration::from_millis(5),
        ..NatConfig::default()
    };
    assert!(punch_or_relay(&lonely, &[], 1, &blocked).is_err());

    // Relay fallback: registra tokens e encaminha payload.
    let mut relay = RelayServer::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let relay_addr = relay.local_addr().unwrap();
    let c1 = UdpSocket::bind("127.0.0.1:0").unwrap();
    let c2 = UdpSocket::bind("127.0.0.1:0").unwrap();
    c1.send_to(b"GNREG!!\x01\x00\x00\x00", relay_addr).unwrap();
    c2.send_to(b"GNREG!!\x02\x00\x00\x00", relay_addr).unwrap();
    for _ in 0..10 {
        relay.poll_once().unwrap();
    }
    assert!(relay.route(1).is_some() && relay.route(2).is_some());
    send_via_relay(&c2, relay_addr, 1, b"ping").unwrap();
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        relay.poll_once().unwrap();
        let mut buf = [0u8; 64];
        if let Ok((len, _)) = c1.recv_from(&mut buf) {
            assert!(len >= 4);
            let src_token = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
            assert_eq!(src_token, 2);
            assert_eq!(&buf[4..len], b"ping");
            break;
        }
        assert!(Instant::now() < deadline, "relay não encaminhou");
        std::thread::yield_now();
    }
    let cfg = NatConfig {
        relay: Some(relay_addr),
        punch_attempts: 1,
        probe_timeout: Duration::from_millis(5),
        ..NatConfig::default()
    };
    assert_eq!(
        punch_or_relay(&lonely, &[], 7, &cfg).unwrap(),
        NatRoute::Relay(relay_addr)
    );
}

#[test]
fn dht_announce_resolve_revoke_and_malformed() {
    let room = [0x5a; 32];
    let b = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 2, vec![]).unwrap();
    let b_addr = b.local_addr().unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_b = stop.clone();
    let server = std::thread::spawn(move || {
        let mut b = b;
        while !stop_b.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = b.poll_once();
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let a_addr: SocketAddr = "127.0.0.1:41001".parse().unwrap();
    let mut a = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 1, vec![b_addr]).unwrap();
    a.announce(room, a_addr, 0, Duration::from_secs(5)).unwrap();
    assert!(matches!(
        DhtNode::bind("127.0.0.1:0".parse().unwrap(), 9, vec![])
            .unwrap()
            .announce(room, a_addr, 0, Duration::from_secs(1)),
        Err(net::DhtError::Offline)
    ));
    std::thread::sleep(Duration::from_millis(20));
    let mut c = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 3, vec![b_addr]).unwrap();
    assert_eq!(
        c.resolve(room, Duration::from_millis(500)).unwrap(),
        Some(a_addr)
    );
    // Malformado não derruba nem vira registro.
    assert!(
        c.handle_datagram(&[0, 1, 2], "127.0.0.1:1".parse().unwrap())
            .is_err()
    );
    // Revoke chega ao bootstrap; um nó novo não resolve mais.
    a.revoke(room).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    let mut d = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 4, vec![b_addr]).unwrap();
    assert_eq!(d.resolve(room, Duration::from_millis(120)).unwrap(), None);
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    server.join().unwrap();
    // Codec: roundtrip e truncamento.
    let msg = DhtMessage::Ping { id: 7 };
    let bytes = msg.encode();
    assert_eq!(DhtMessage::decode(&bytes).unwrap(), msg);
    for cut in 0..bytes.len() {
        assert!(DhtMessage::decode(&bytes[..cut]).is_err());
    }
}

fn run_sync_pair(rounds: u64) -> (u64, Vec<SessionCore<DummySim>>) {
    let mut a = SessionCore::new(SessionConfig::new([9; 32], 0, 2, 42), DummySim::new(0)).unwrap();
    let mut b = SessionCore::new(SessionConfig::new([9; 32], 1, 2, 42), DummySim::new(0)).unwrap();
    for round in 0..rounds {
        let fa = if round % 2 == 0 {
            frame(&["right"])
        } else {
            frame(&["right", "fire"])
        };
        let fb = frame(&["left"]);
        a.tick(vec![(0, fa)]).unwrap();
        b.tick(vec![(1, fb)]).unwrap();
        let mut msgs = Vec::new();
        for (from, s) in [(0u8, &mut a), (1u8, &mut b)] {
            for (to, m) in s.drain_outbox() {
                msgs.push((from, to, m));
            }
        }
        // Reordena/atrasa um round ocasionalmente para exercitar rollback.
        if round % 3 == 0 {
            msgs.reverse();
        }
        for (from, to, m) in msgs {
            let target = if to == 0 { &mut a } else { &mut b };
            let _ = target.handle(from, m).or_else(|e| match e {
                net::SessionError::Snapshot(_) => Ok(()),
                other => Err(other),
            });
        }
    }
    let checksum = a.rollback().checksum();
    assert_eq!(checksum, b.rollback().checksum());
    assert_eq!(a.sim().held, b.sim().held);
    (checksum, vec![a, b])
}

#[test]
fn session_sync_replay_is_deterministic_and_handshake_rejects_mismatch() {
    let (c1, _) = run_sync_pair(8);
    let (c2, _) = run_sync_pair(8);
    assert_eq!(c1, c2);
    let local = SessionConfig::new([1; 32], 0, 2, 7).handshake();
    let mut remote = local.clone();
    remote.player = 1;
    assert!(validate_handshake(&local, &remote).is_ok());
    remote.version = PROTOCOL_VERSION + 1;
    assert!(validate_handshake(&local, &remote).is_err());
    remote.version = PROTOCOL_VERSION;
    remote.math_backend = 2;
    assert!(validate_handshake(&local, &remote).is_err());
    remote.math_backend = local.math_backend;
    remote.room_id = [2; 32];
    assert!(validate_handshake(&local, &remote).is_err());
}

#[test]
fn session_resync_and_corrupt_snapshot_rejection() {
    let cfg = |id| {
        let mut c = SessionConfig::new([4; 32], id, 2, 9);
        c.rollback_window = 2;
        c.checksum_interval = 1;
        c.heartbeat_interval = 1;
        c.timeout_ticks = 20;
        c
    };
    let mut coord = SessionCore::new(cfg(0), DummySim::new(10)).unwrap();
    let mut peer = SessionCore::new(cfg(1), DummySim::new(999)).unwrap();
    for _ in 0..6u64 {
        coord.tick(vec![(0, frame(&["a"]))]).unwrap();
        peer.tick(vec![(1, frame(&["b"]))]).unwrap();
        while {
            let mut any = false;
            let mut msgs = Vec::new();
            for (from, s) in [(0u8, &mut coord), (1u8, &mut peer)] {
                for (to, m) in s.drain_outbox() {
                    any = true;
                    msgs.push((from, to, m));
                }
            }
            for (from, to, m) in msgs {
                let target = if to == 0 { &mut coord } else { &mut peer };
                let _ = target.handle(from, m);
            }
            any
        } {}
        if peer.resync_count > 0 {
            break;
        }
    }
    assert!(
        peer.resync_count > 0,
        "resync não ocorreu: {}",
        peer.resync_count
    );
    assert_eq!(coord.rollback().checksum(), peer.rollback().checksum());
    // Snapshot corrompido não aplica parcialmente.
    let before = peer.rollback().checksum();
    let bad = NetMessage::SnapshotChunk {
        snapshot_id: 99,
        seq: 0,
        total: 1,
        tick: 0,
        expected_hash: 0xdeadbeef,
        bytes: b"corrompido".to_vec(),
    };
    assert!(peer.handle(0, bad).is_err());
    assert_eq!(peer.rollback().checksum(), before);
}

#[test]
fn session_failover_takeover_and_resync() {
    let cfg = |id| {
        let mut c = SessionConfig::new([6; 32], id, 3, 11);
        c.checksum_interval = 2;
        c.heartbeat_interval = 1;
        c.timeout_ticks = 5;
        c
    };
    let mut s: Vec<SessionCore<DummySim>> = (0..3)
        .map(|id| SessionCore::new(cfg(id), DummySim::new(0)).unwrap())
        .collect();
    let route = |sessions: &mut Vec<SessionCore<DummySim>>, active: &[usize]| {
        let mut msgs = Vec::new();
        for (from, sess) in sessions.iter_mut().enumerate() {
            for (to, m) in sess.drain_outbox() {
                msgs.push((from, to, m));
            }
        }
        for (from, to, m) in msgs {
            let idx = to as usize;
            if idx < sessions.len() && active.contains(&idx) {
                let _ = sessions[idx].handle(from as u8, m);
            }
        }
    };
    for _ in 0..4 {
        for (idx, sess) in s.iter_mut().enumerate() {
            sess.tick(vec![(idx as u8, frame(&["x"]))]).unwrap();
        }
        route(&mut s, &[0, 1, 2]);
    }
    assert_eq!(s[0].coordinator(), 0);
    assert_eq!(s[0].shadow(), 1);
    // Coordenador 0 cai; 1 (shadow) e 2 continuam.
    for _ in 0..8 {
        s[1].tick(vec![(1, frame(&["x"]))]).unwrap();
        s[2].tick(vec![(2, frame(&["x"]))]).unwrap();
        route(&mut s, &[1, 2]);
    }
    assert_eq!(s[1].coordinator(), 1);
    assert_eq!(s[2].coordinator(), 1);
    assert!(s[1].failover_count >= 1 && s[2].failover_count >= 1);
    assert_eq!(s[1].token(), s[2].token());
}

#[test]
fn protocol_limits_and_math_backend() {
    let huge = vec![0u8; MAX_PAYLOAD];
    let msg = NetMessage::Input {
        tick: 0,
        player: 0,
        data: huge,
    };
    let bytes = msg.encode();
    assert!(bytes.len() > MAX_PAYLOAD);
    assert!(NetMessage::decode(&bytes).is_err());
    let h = Handshake {
        version: PROTOCOL_VERSION,
        room_id: [0; 32],
        player: 0,
        seed: 0,
        players: 2,
        code_hash: 0,
        assets_hash: 0,
        math_backend: 1,
    };
    assert_eq!(h.math_backend, 1);
    let encoded = frame(&["a"]).encode();
    assert_eq!(PlayerFrame::decode(&encoded).unwrap(), frame(&["a"]));
}

#[test]
fn dht_rejects_invalid_signature_and_tampered_records() {
    let mut node = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 2, vec![]).unwrap();
    let room = [0x33u8; 32];
    let addr: SocketAddr = "127.0.0.1:48001".parse().unwrap();
    let good = sign_record([7u8; 32], room, addr, 0, 5_000);
    assert!(good.verify(&room));
    let from: SocketAddr = "127.0.0.1:48000".parse().unwrap();
    node.handle_datagram(
        &DhtMessage::Store {
            id: 1,
            room,
            record: good.clone(),
        }
        .encode(),
        from,
    )
    .unwrap();
    assert_eq!(
        node.resolve(room, Duration::from_millis(1)).unwrap(),
        Some(addr),
        "registro assinado v?lido ? armazenado"
    );

    // Assinatura alterada / campo alterado ap?s assinar: rejeitado em Store/Value.
    let room2 = [0x44u8; 32];
    let mut tampered = sign_record([8u8; 32], room2, addr, 0, 5_000);
    tampered.addr = "127.0.0.1:48002".parse().unwrap();
    assert!(!tampered.verify(&room2));
    let err = node
        .handle_datagram(
            &DhtMessage::Store {
                id: 3,
                room: room2,
                record: tampered.clone(),
            }
            .encode(),
            "127.0.0.1:48003".parse().unwrap(),
        )
        .unwrap_err();
    assert!(matches!(err, net::DhtError::Malformed(_)));
    assert_eq!(
        node.resolve(room2, Duration::from_millis(1)).unwrap(),
        None,
        "registro com assinatura inv?lida n?o foi armazenado"
    );
    let err = node
        .handle_datagram(
            &DhtMessage::Value {
                id: 4,
                room: room2,
                record: Some(tampered),
            }
            .encode(),
            "127.0.0.1:48004".parse().unwrap(),
        )
        .unwrap_err();
    assert!(matches!(err, net::DhtError::Malformed(_)));
    let mut bad_sig = sign_record([9u8; 32], room2, addr, 0, 5_000);
    bad_sig.signature[0] ^= 1;
    assert!(!bad_sig.verify(&room2));
    assert!(!good.verify(&room2), "assinatura ? vinculada ? sala");
    // relay TURN opcional tamb?m entra na assinatura e no wire.
    let relay: SocketAddr = "203.0.113.50:5000".parse().unwrap();
    let signed = net::dht_codec::sign_record_full(
        [7u8; 32],
        room,
        addr,
        0,
        5_000,
        "ufrag",
        "pwd",
        Some(relay),
    );
    assert!(signed.verify(&room));
    let mut tampered_relay = signed.clone();
    tampered_relay.relay_addr = Some("203.0.113.51:5000".parse().unwrap());
    assert!(!tampered_relay.verify(&room));
    let msg = DhtMessage::Value {
        id: 9,
        room,
        record: Some(signed),
    };
    assert_eq!(DhtMessage::decode(&msg.encode()).unwrap(), msg);
}

#[derive(Default)]
struct SimNat {
    allowed: BTreeSet<SocketAddr>,
}
impl SimNat {
    fn outbound(&mut self, dest: SocketAddr) {
        self.allowed.insert(dest);
    }
    fn inbound(&self, from: SocketAddr, payload: &[u8]) -> Option<Vec<u8>> {
        self.allowed.contains(&from).then(|| payload.to_vec())
    }
}

#[test]
fn simulated_restricted_nat_requires_simultaneous_hole_punch() {
    let a_ext: SocketAddr = "203.0.113.10:40001".parse().unwrap();
    let b_ext: SocketAddr = "198.51.100.20:40002".parse().unwrap();
    let token = 0x1122_3344u32;
    let mut probe = Vec::from(&PUNCH_MAGIC[..]);
    probe.extend_from_slice(&token.to_le_bytes());
    let mut nat_a = SimNat::default();
    let mut nat_b = SimNat::default();
    assert!(
        nat_b.inbound(a_ext, &probe).is_none(),
        "NAT restrito descarta inbound sem hole aberto"
    );
    // Hole punching simult?neo: ambos abrem o mapeamento para o exterior do outro.
    nat_a.outbound(b_ext);
    nat_b.outbound(a_ext);
    let delivered_b = nat_b
        .inbound(a_ext, &probe)
        .expect("NAT B j? abriu hole para A");
    let pong = pong_for(&delivered_b).expect("PUNCH gera PONG com token");
    let delivered_a = nat_a
        .inbound(b_ext, &pong)
        .expect("NAT A abriu hole para B");
    assert_eq!(&delivered_a[..7], PONG_MAGIC);
    assert_eq!(&delivered_a[7..], &token.to_le_bytes());
}

#[test]
fn ice_connect_selects_prioritized_direct_pair_and_relay_fallback() {
    use net::ice::{IceCredentials, IceRole};
    let a = UdpSocket::bind("127.0.0.1:0").unwrap();
    let b = UdpSocket::bind("127.0.0.1:0").unwrap();
    a.set_nonblocking(true).unwrap();
    b.set_nonblocking(true).unwrap();
    let a_addr = a.local_addr().unwrap();
    let b_addr = b.local_addr().unwrap();
    let ca = IceCredentials::from_seed(b"ice-a");
    let cb = IceCredentials::from_seed(b"ice-b");
    let cfg = NatConfig {
        stun_servers: vec![],
        relay: None,
        punch_attempts: 4,
        probe_timeout: Duration::from_millis(800),
    };
    let mut agent_a = IceAgent::new(IceRole::Controlling, ca.clone(), 100);
    agent_a.set_remote_credentials(cb.clone());
    agent_a.add_local(CandidateKind::Host, a_addr);
    agent_a.add_remote(CandidateKind::Host, b_addr);
    let mut agent_b = IceAgent::new(IceRole::Controlled, cb.clone(), 200);
    agent_b.set_remote_credentials(ca.clone());
    agent_b.add_local(CandidateKind::Host, b_addr);
    agent_b.add_remote(CandidateKind::Host, a_addr);
    let cfg_b = cfg.clone();
    let peer_b = std::thread::spawn(move || {
        let route = agent_b.connect(&b, 2, &cfg_b).unwrap();
        (route, agent_b.selected)
    });
    let route_a = agent_a.connect(&a, 1, &cfg).unwrap();
    assert_eq!(route_a, NatRoute::Direct(b_addr));
    let sel_a = agent_a.selected.expect("controlling selecionou par");
    assert_eq!(sel_a.state, PairState::Succeeded);
    assert!(sel_a.nominated);
    let (route_b, sel_b) = peer_b.join().unwrap();
    assert_eq!(route_b, NatRoute::Direct(a_addr));
    assert!(sel_b.unwrap().nominated);
    assert!(
        agent_a.checks_sent >= 2,
        "check inicial + nomination USE-CANDIDATE"
    );

    // Sem resposta direta: relay fallback expl?cito, nunca silencioso.
    let quiet = UdpSocket::bind("127.0.0.1:0").unwrap();
    quiet.set_nonblocking(true).unwrap();
    let dead: SocketAddr = "127.0.0.1:9".parse().unwrap();
    let mut relay = RelayServer::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let relay_server = relay.local_addr().unwrap();
    let no_route = NatConfig {
        relay: None,
        punch_attempts: 1,
        probe_timeout: Duration::from_millis(20),
        ..NatConfig::default()
    };
    let c = IceCredentials::from_seed(b"ice-c");
    let r = IceCredentials::from_seed(b"ice-r");
    let mut ice_fail = IceAgent::new(IceRole::Controlling, c.clone(), 1);
    ice_fail.set_remote_credentials(r.clone());
    ice_fail.add_local(CandidateKind::Host, quiet.local_addr().unwrap());
    ice_fail.add_remote(CandidateKind::Host, dead);
    assert!(matches!(
        ice_fail.connect(&quiet, 1, &no_route),
        Err(net::NatError::NoRoute)
    ));
    let relay_cfg = NatConfig {
        relay: Some(relay_server),
        ..no_route
    };
    let mut ice_relay = IceAgent::new(IceRole::Controlling, c, 2);
    ice_relay.set_remote_credentials(r);
    ice_relay.add_local(CandidateKind::Host, quiet.local_addr().unwrap());
    ice_relay.add_remote(CandidateKind::Host, dead);
    assert_eq!(
        ice_relay.connect(&quiet, 2, &relay_cfg).unwrap(),
        NatRoute::Relay(relay_server)
    );
    assert_eq!(ice_relay.selected.unwrap().state, PairState::Succeeded);
    let _ = relay.poll_once();
    assert_eq!(relay.route(2), Some(quiet.local_addr().unwrap()));
}

#[test]
fn udp_transport_relay_path_roundtrips_and_filters_malformed() {
    let mut relay = RelayServer::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let relay_addr = relay.local_addr().unwrap();
    let socket_a = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let socket_b = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    socket_a.set_nonblocking(true).unwrap();
    socket_b.set_nonblocking(true).unwrap();
    let mut a = net::UdpTransport::from_socket_relay(socket_a, relay_addr, 1).unwrap();
    let mut b = net::UdpTransport::from_socket_relay(socket_b, relay_addr, 2).unwrap();
    let peer_b = net::relay_peer_addr(2);
    a.send(peer_b, b"hello", false).unwrap();
    let mut got = None;
    for _ in 0..200 {
        relay.poll_once().unwrap();
        let _ = a.poll().unwrap();
        for pkt in b.poll().unwrap() {
            got = Some(pkt);
        }
        if got.is_some() {
            break;
        }
        std::thread::yield_now();
    }
    let pkt = got.expect("transporte relay precisa entregar mensagem");
    assert_eq!(pkt.payload, b"hello");
    assert_eq!(pkt.from, net::relay_peer_addr(1));
    // Resposta de B para A tamb?m atravessa o relay com token de origem 2.
    b.send(net::relay_peer_addr(1), b"pong", false).unwrap();
    let mut reply = None;
    for _ in 0..200 {
        relay.poll_once().unwrap();
        let _ = b.poll().unwrap();
        for pkt in a.poll().unwrap() {
            reply = Some(pkt);
        }
        if reply.is_some() {
            break;
        }
        std::thread::yield_now();
    }
    let reply = reply.expect("relay deve entregar volta");
    assert_eq!(reply.payload, b"pong");
    assert_eq!(reply.from, net::relay_peer_addr(2));
}

#[derive(Default)]
struct SimProxyNet {
    allowed: BTreeMap<SocketAddr, BTreeSet<SocketAddr>>,
    queues: BTreeMap<SocketAddr, std::collections::VecDeque<(Vec<u8>, SocketAddr)>>,
}

struct SimNatSocket {
    internal: SocketAddr,
    external: SocketAddr,
    net: std::sync::Arc<std::sync::Mutex<SimProxyNet>>,
}

impl net::PacketSocket for SimNatSocket {
    fn send_to(&self, buf: &[u8], dst: SocketAddr) -> std::io::Result<usize> {
        let mut net = self.net.lock().unwrap();
        net.allowed.entry(self.external).or_default().insert(dst);
        if let Some(q) = net.queues.get_mut(&dst) {
            q.push_back((buf.to_vec(), self.external));
        }
        Ok(buf.len())
    }
    fn recv_from(&self, buf: &mut [u8]) -> std::io::Result<(usize, SocketAddr)> {
        let mut net = self.net.lock().unwrap();
        let allowed = net.allowed.get(&self.external).cloned().unwrap_or_default();
        let queue = net.queues.entry(self.external).or_default();
        while let Some((data, from)) = queue.pop_front() {
            if allowed.contains(&from) {
                let n = data.len().min(buf.len());
                buf[..n].copy_from_slice(&data[..n]);
                return Ok((n, from));
            }
        }
        Err(std::io::Error::new(std::io::ErrorKind::WouldBlock, "empty"))
    }
    fn local_addr(&self) -> std::io::Result<SocketAddr> {
        Ok(self.internal)
    }
}

#[test]
fn ice_full_handshake_over_simulated_nat_proxy_sockets() {
    use net::ice::{IceCredentials, IceRole};
    let a_in: SocketAddr = "10.0.0.1:5000".parse().unwrap();
    let a_ext: SocketAddr = "203.0.113.1:40001".parse().unwrap();
    let b_in: SocketAddr = "10.0.0.2:5000".parse().unwrap();
    let b_ext: SocketAddr = "203.0.113.2:40002".parse().unwrap();
    let mut net = SimProxyNet::default();
    net.queues.insert(a_ext, Default::default());
    net.queues.insert(b_ext, Default::default());
    let net = std::sync::Arc::new(std::sync::Mutex::new(net));
    let sock_a = SimNatSocket {
        internal: a_in,
        external: a_ext,
        net: net.clone(),
    };
    let sock_b = SimNatSocket {
        internal: b_in,
        external: b_ext,
        net: net.clone(),
    };
    let ca = IceCredentials::from_seed(b"proxy-a");
    let cb = IceCredentials::from_seed(b"proxy-b");
    let cfg = NatConfig {
        stun_servers: vec![],
        relay: None,
        punch_attempts: 4,
        probe_timeout: Duration::from_millis(1200),
    };
    let mut a = IceAgent::new(IceRole::Controlling, ca.clone(), 11);
    a.set_remote_credentials(cb.clone());
    a.add_local(CandidateKind::Host, a_in);
    a.add_local(CandidateKind::ServerReflexive, a_ext);
    a.add_remote(CandidateKind::ServerReflexive, b_ext);
    let mut b = IceAgent::new(IceRole::Controlled, cb, 22);
    b.set_remote_credentials(ca);
    b.add_local(CandidateKind::Host, b_in);
    b.add_local(CandidateKind::ServerReflexive, b_ext);
    b.add_remote(CandidateKind::ServerReflexive, a_ext);
    let cfg_b = cfg.clone();
    let tb = std::thread::spawn(move || {
        let r = b.connect(&sock_b, 2, &cfg_b);
        (r, b.selected, b.checks_received)
    });
    let ra = a
        .connect(&sock_a, 1, &cfg)
        .expect("A atravessou NAT simulado");
    let (rb, sel_b, b_recv) = tb.join().unwrap();
    let rb = rb.expect("B atravessou NAT simulado");
    assert_eq!(ra, NatRoute::Direct(b_ext));
    assert_eq!(rb, NatRoute::Direct(a_ext));
    assert!(a.checks_sent >= 2 && a.checks_received >= 1);
    assert!(b_recv >= 1);
    assert!(a.selected.unwrap().nominated);
    assert!(sel_b.unwrap().nominated);
}

#[test]
fn ice_mesh_three_peers_select_direct_pairs_simultaneously() {
    use net::ice::{IceCredentials, IceRole};
    use std::collections::BTreeMap;
    let addrs: Vec<SocketAddr> = (0..3)
        .map(|_| {
            let s = UdpSocket::bind("127.0.0.1:0").unwrap();
            s.set_nonblocking(true).unwrap();
            s.local_addr().unwrap()
        })
        .collect();
    let creds: Vec<IceCredentials> = (0..3)
        .map(|i| IceCredentials::from_seed(format!("mesh-{i}").as_bytes()))
        .collect();
    let cfg = NatConfig {
        stun_servers: vec![],
        relay: None,
        punch_attempts: 4,
        probe_timeout: Duration::from_millis(1500),
    };
    let mut handles = Vec::new();
    for i in 0..3u8 {
        let sock = UdpSocket::bind(addrs[usize::from(i)]).unwrap();
        sock.set_nonblocking(true).unwrap();
        let mut agents = BTreeMap::new();
        for j in 0..3u8 {
            if i == j {
                continue;
            }
            let role = if i < j {
                IceRole::Controlling
            } else {
                IceRole::Controlled
            };
            let mut agent = IceAgent::new(
                role,
                creds[usize::from(i)].clone(),
                100 + u64::from(i) * 10 + u64::from(j),
            );
            agent.set_remote_credentials(creds[usize::from(j)].clone());
            agent.add_local(CandidateKind::Host, addrs[usize::from(i)]);
            agent.add_remote(CandidateKind::Host, addrs[usize::from(j)]);
            agents.insert(j, agent);
        }
        let cfg_t = cfg.clone();
        handles.push(std::thread::spawn(move || {
            let routes = net::connect_mesh(&sock, &mut agents, u32::from(i) + 1, &cfg_t).unwrap();
            let nominated = agents
                .values()
                .all(|a| a.selected.is_some_and(|p| p.nominated));
            let sent: u32 = agents.values().map(|a| a.checks_sent).sum();
            (routes, nominated, sent)
        }));
    }
    for (i, handle) in handles.into_iter().enumerate() {
        let (routes, nominated, sent) = handle.join().unwrap();
        assert_eq!(routes.len(), 2, "peer {i} conectou aos 2 peers");
        assert!(nominated, "peer {i} nominou todos os pares");
        assert!(sent >= 2, "peer {i} enviou checks: {sent}");
        for (j, route) in routes {
            assert_eq!(route, NatRoute::Direct(addrs[usize::from(j)]));
        }
    }
}
