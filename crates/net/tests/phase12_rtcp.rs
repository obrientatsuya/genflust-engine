//! RTP/RTCP multiplexado sobre o data path TURN/ChannelData (ENG-12-09):
//! prova que o subset RTCP (SR/RR/BYE/APP) e RTP (header fixo) trafegam pelo
//! mesmo socket/alocação ICE/TURN com demux RFC 5761.

use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use net::rtcp::{self, MediaDatagram, ReportBlock, RtcpCompound, RtcpPacket, SenderInfo};
use net::rtp::{RtpHeader, RtpPacket};
use net::{TurnClient, TurnClientConfig, TurnConfig, TurnServer};

const TIMEOUT: Duration = Duration::from_millis(1500);

fn client_socket() -> UdpSocket {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_nonblocking(true).unwrap();
    socket
}

fn config(server: SocketAddr) -> TurnClientConfig {
    TurnClientConfig {
        server,
        username: "peer".into(),
        password: "segredo".into(),
        lifetime_secs: 60,
    }
}

#[test]
fn rtp_and_rtcp_mux_roundtrip_over_turn_channel_data() {
    let server = TurnServer::bind(
        "127.0.0.1:0".parse().unwrap(),
        TurnConfig {
            realm: "genflust".into(),
            nonce: "nonce-rtcp".into(),
            username: "peer".into(),
            password: "segredo".into(),
            lifetime_secs: 60,
        },
    )
    .unwrap();
    let turn_addr = server.local_addr().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_t = stop.clone();
    let handle = std::thread::spawn(move || {
        let mut server = server;
        while !stop_t.load(Ordering::Relaxed) {
            let _ = server.poll_once();
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let sock_a = client_socket();
    let sock_b = client_socket();
    let mut ca = TurnClient::new(config(turn_addr));
    let mut cb = TurnClient::new(config(turn_addr));
    let ra = ca.allocate(&sock_a, TIMEOUT).unwrap();
    let rb = cb.allocate(&sock_b, TIMEOUT).unwrap();
    ca.create_permission(&sock_a, rb, TIMEOUT).unwrap();
    cb.create_permission(&sock_b, ra, TIMEOUT).unwrap();
    ca.bind_channel(&sock_a, rb, TIMEOUT).unwrap();
    cb.bind_channel(&sock_b, ra, TIMEOUT).unwrap();
    let mut ta = net::UdpTransport::from_socket_turn(sock_a, ca);
    let mut tb = net::UdpTransport::from_socket_turn(sock_b, cb);

    let rtp = RtpPacket {
        header: RtpHeader {
            marker: true,
            payload_type: 96,
            sequence: 1,
            timestamp: 9000,
            ssrc: 0xaaaa_0001,
            csrcs: vec![0xbbbb_0002],
        },
        payload: b"frame".to_vec(),
    };
    let rtcp = RtcpCompound {
        packets: vec![
            RtcpPacket::SenderReport {
                sender: SenderInfo {
                    ssrc: 0xaaaa_0001,
                    ntp_msw: 0xe800_0001,
                    ntp_lsw: 0x0000_0002,
                    rtp_timestamp: 9000,
                    packet_count: 1,
                    octet_count: 5,
                },
                reports: vec![ReportBlock {
                    ssrc: 0xbbbb_0002,
                    fraction_lost: 12,
                    cumulative_lost: 3,
                    highest_seq: 10,
                    jitter: 4,
                    lsr: 7,
                    dlsr: 8,
                }],
            },
            RtcpPacket::Bye {
                ssrcs: vec![0xaaaa_0001],
                reason: Some("done".into()),
            },
        ],
    };
    ta.send(rb, &rtp.encode().unwrap(), false).unwrap();
    ta.send(rb, &rtcp.encode().unwrap(), false).unwrap();

    let mut received = Vec::new();
    let deadline = std::time::Instant::now() + TIMEOUT;
    while std::time::Instant::now() < deadline && received.len() < 2 {
        for pkt in tb.poll().unwrap() {
            assert_eq!(pkt.from, ra);
            received.push(pkt.payload);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(received.len(), 2, "RTP + RTCP recebidos via TURN");
    let mut saw_rtp = false;
    let mut saw_rtcp = false;
    for payload in received {
        match rtcp::demux(&payload).unwrap() {
            MediaDatagram::Rtp(p) => {
                assert_eq!(p, rtp);
                saw_rtp = true;
            }
            MediaDatagram::Rtcp(c) => {
                assert_eq!(c, rtcp);
                saw_rtcp = true;
            }
        }
    }
    assert!(saw_rtp && saw_rtcp);

    // Sentido inverso: RTCP RR + APP multiplexado no mesmo canal.
    let reply = RtcpCompound {
        packets: vec![
            RtcpPacket::ReceiverReport {
                ssrc: 0xbbbb_0002,
                reports: vec![],
            },
            RtcpPacket::App {
                subtype: 1,
                ssrc: 0xbbbb_0002,
                name: *b"TEST",
                data: b"pong".to_vec(),
            },
        ],
    };
    tb.send(ra, &reply.encode().unwrap(), false).unwrap();
    let mut got = None;
    let deadline = std::time::Instant::now() + TIMEOUT;
    while std::time::Instant::now() < deadline && got.is_none() {
        if let Some(pkt) = ta.poll().unwrap().into_iter().next() {
            assert_eq!(pkt.from, rb);
            got = Some(pkt.payload);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let payload = got.expect("A recebeu RTCP de volta via TURN");
    match rtcp::demux(&payload).unwrap() {
        MediaDatagram::Rtcp(c) => {
            assert_eq!(c.packets[0], reply.packets[0]);
            assert_eq!(c.packets[1], reply.packets[1]);
        }
        MediaDatagram::Rtp(_) => panic!("esperava RTCP"),
    }
    stop.store(true, Ordering::Relaxed);
    handle.join().unwrap();
}
