//! Testes do servidor/cliente TURN (ENG-12-09): challenge 401 long-term auth,
//! Allocate/Refresh, CreatePermission, ChannelBind/ChannelData, Send/Data
//! Indication e rejeição de senha/assinatura inválida.

use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use net::turn_wire::{ATTR_DATA, ATTR_MESSAGE_INTEGRITY, TurnMessage};
use net::{TurnClient, TurnClientConfig, TurnConfig, TurnServer};

const TIMEOUT: Duration = Duration::from_millis(1200);

fn spawn_turn(config: TurnConfig) -> (SocketAddr, Arc<AtomicBool>, std::thread::JoinHandle<()>) {
    let server = TurnServer::bind("127.0.0.1:0".parse().unwrap(), config).unwrap();
    let addr = server.local_addr().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_t = stop.clone();
    let handle = std::thread::spawn(move || {
        let mut server = server;
        while !stop_t.load(Ordering::Relaxed) {
            let _ = server.poll_once();
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    (addr, stop, handle)
}

fn config(server: SocketAddr, user: &str, pass: &str) -> TurnClientConfig {
    TurnClientConfig {
        server,
        username: user.into(),
        password: pass.into(),
        lifetime_secs: 60,
    }
}

fn client_socket() -> UdpSocket {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_nonblocking(true).unwrap();
    socket
}

#[test]
fn turn_long_term_auth_rejects_wrong_password_and_allocates() {
    let (addr, stop, handle) = spawn_turn(TurnConfig {
        realm: "genflust".into(),
        nonce: "nonce-1".into(),
        username: "alice".into(),
        password: "secret".into(),
        lifetime_secs: 60,
    });
    let sock = client_socket();
    let mut bad = TurnClient::new(config(addr, "alice", "errada"));
    assert!(matches!(
        bad.allocate(&sock, TIMEOUT),
        Err(net::turn_wire::TurnError::Unauthorized)
    ));
    let mut good = TurnClient::new(config(addr, "alice", "secret"));
    let relayed = good.allocate(&sock, TIMEOUT).expect("allocate autenticado");
    assert_eq!(good.relayed_addr(), Some(relayed));
    assert!(good.mapped_addr().is_some());
    assert_eq!(good.server_addr(), addr);
    stop.store(true, Ordering::Relaxed);
    handle.join().unwrap();
}

#[test]
fn turn_permissions_channels_data_refresh_and_indication_roundtrip() {
    let (addr, stop, handle) = spawn_turn(TurnConfig {
        realm: "genflust".into(),
        nonce: "nonce-2".into(),
        username: "u".into(),
        password: "p".into(),
        lifetime_secs: 60,
    });
    let sock_a = client_socket();
    let sock_b = client_socket();
    let mut a = TurnClient::new(config(addr, "u", "p"));
    let mut b = TurnClient::new(config(addr, "u", "p"));
    let relay_a = a.allocate(&sock_a, TIMEOUT).unwrap();
    let relay_b = b.allocate(&sock_b, TIMEOUT).unwrap();
    assert_ne!(relay_a, relay_b);
    a.create_permission(&sock_a, relay_b, TIMEOUT).unwrap();
    b.create_permission(&sock_b, relay_a, TIMEOUT).unwrap();
    let ch_a = a.bind_channel(&sock_a, relay_b, TIMEOUT).unwrap();
    assert_eq!(a.channel_for(relay_b), Some(ch_a));
    b.bind_channel(&sock_b, relay_a, TIMEOUT).unwrap();

    // ChannelData A -> servidor -> relay -> B.
    a.send(&sock_a, relay_b, b"ping-channel", TIMEOUT).unwrap();
    let mut buf = [0u8; 2048];
    let mut got = None;
    let deadline = std::time::Instant::now() + TIMEOUT;
    while std::time::Instant::now() < deadline && got.is_none() {
        if let Ok((len, from)) = sock_b.recv_from(&mut buf)
            && from == addr
        {
            got = b.decode_from_server(&buf[..len]);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let (from, data) = got.expect("B recebeu ChannelData");
    assert_eq!(from, relay_a);
    assert_eq!(data, b"ping-channel");

    // Resposta B -> A via ChannelData.
    b.send(&sock_b, relay_a, b"pong-channel", TIMEOUT).unwrap();
    let mut got = None;
    let deadline = std::time::Instant::now() + TIMEOUT;
    while std::time::Instant::now() < deadline && got.is_none() {
        if let Ok((len, from)) = sock_a.recv_from(&mut buf)
            && from == addr
        {
            got = a.decode_from_server(&buf[..len]);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(got, Some((relay_b, b"pong-channel".to_vec())));

    // Refresh renova e depois encerra a alocação (lifetime 0).
    a.refresh(&sock_a, 30, TIMEOUT).unwrap();
    assert!(!a.needs_refresh(std::time::Instant::now()));
    a.refresh(&sock_a, 0, TIMEOUT).unwrap();

    // Send/Data Indication: B sem channel binding ainda recebe Data Indication.
    let (addr2, stop2, handle2) = spawn_turn(TurnConfig {
        realm: "genflust".into(),
        nonce: "nonce-3".into(),
        username: "u".into(),
        password: "p".into(),
        lifetime_secs: 60,
    });
    let sa = client_socket();
    let sb = client_socket();
    let mut ca = TurnClient::new(config(addr2, "u", "p"));
    let mut cb = TurnClient::new(config(addr2, "u", "p"));
    let ra = ca.allocate(&sa, TIMEOUT).unwrap();
    let rb = cb.allocate(&sb, TIMEOUT).unwrap();
    ca.create_permission(&sa, rb, TIMEOUT).unwrap();
    cb.create_permission(&sb, ra, TIMEOUT).unwrap();
    ca.send_indication(&sa, rb, b"indication").unwrap();
    let mut got = None;
    let deadline = std::time::Instant::now() + TIMEOUT;
    while std::time::Instant::now() < deadline && got.is_none() {
        if let Ok((len, from)) = sb.recv_from(&mut buf)
            && from == addr2
        {
            got = cb.decode_from_server(&buf[..len]);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(got, Some((ra, b"indication".to_vec())));
    stop2.store(true, Ordering::Relaxed);
    handle2.join().unwrap();

    stop.store(true, Ordering::Relaxed);
    handle.join().unwrap();
}

#[test]
fn turn_wire_rejects_tampered_message_integrity_and_channel_frames() {
    let key = net::turn_wire::long_term_key("u", "r", "p");
    let txid = [3u8; 12];
    let attrs = vec![
        net::turn_wire::attr_username("u"),
        net::turn_wire::attr_realm("r"),
        net::turn_wire::attr_nonce("n"),
        net::turn_wire::attr_data(b"payload"),
    ];
    let pkt = TurnMessage::encode(
        net::turn_wire::CREATE_PERMISSION_REQUEST,
        txid,
        &attrs,
        Some(&key),
    );
    let decoded = TurnMessage::decode(&pkt, Some(&key)).unwrap();
    assert!(decoded.integrity);
    assert_eq!(decoded.get(ATTR_DATA), Some(&b"payload"[..]));
    let pos = pkt
        .windows(2)
        .position(|w| w == ATTR_MESSAGE_INTEGRITY.to_be_bytes())
        .unwrap();
    let mut tampered = pkt.clone();
    tampered[pos + 4] ^= 0x80;
    assert!(TurnMessage::decode(&tampered, Some(&key)).is_err());
    assert!(TurnMessage::decode(&pkt, Some(&[0u8; 16])).is_err());
    let channel = net::turn_wire::encode_channel_data(0x4001, b"abc");
    assert_eq!(
        net::turn_wire::parse_channel_data(&channel).unwrap(),
        (0x4001, b"abc".to_vec())
    );
    assert!(net::turn_wire::parse_channel_data(&channel[..3]).is_err());
}

#[test]
fn udp_transport_over_turn_channel_data_roundtrips() {
    let (addr, stop, handle) = spawn_turn(TurnConfig {
        realm: "genflust".into(),
        nonce: "nonce-transport".into(),
        username: "u".into(),
        password: "p".into(),
        lifetime_secs: 60,
    });
    let sock_a = client_socket();
    let sock_b = client_socket();
    let mut ca = TurnClient::new(config(addr, "u", "p"));
    let mut cb = TurnClient::new(config(addr, "u", "p"));
    let ra = ca.allocate(&sock_a, TIMEOUT).unwrap();
    let rb = cb.allocate(&sock_b, TIMEOUT).unwrap();
    ca.create_permission(&sock_a, rb, TIMEOUT).unwrap();
    cb.create_permission(&sock_b, ra, TIMEOUT).unwrap();
    ca.bind_channel(&sock_a, rb, TIMEOUT).unwrap();
    cb.bind_channel(&sock_b, ra, TIMEOUT).unwrap();
    let mut ta = net::UdpTransport::from_socket_turn(sock_a, ca);
    let mut tb = net::UdpTransport::from_socket_turn(sock_b, cb);
    ta.send(rb, b"ping-turn", false).unwrap();
    let mut got = Vec::new();
    let deadline = std::time::Instant::now() + TIMEOUT;
    while std::time::Instant::now() < deadline && got.is_empty() {
        got = tb.poll().unwrap();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].from, ra);
    assert_eq!(got[0].payload, b"ping-turn");
    tb.send(ra, b"pong-turn", false).unwrap();
    let mut reply = Vec::new();
    let deadline = std::time::Instant::now() + TIMEOUT;
    while std::time::Instant::now() < deadline && reply.is_empty() {
        reply = ta.poll().unwrap();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(reply.len(), 1);
    assert_eq!(reply[0].from, rb);
    assert_eq!(reply[0].payload, b"pong-turn");
    stop.store(true, Ordering::Relaxed);
    handle.join().unwrap();
}
