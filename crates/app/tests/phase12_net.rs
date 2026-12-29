#![cfg(feature = "net")]
//! ENG-12-07/11: rollback real sobre `Project` + runtime UDP com dois peers,
//! handshake, predição/correção e determinismo (feature `net`).

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use app::{NetRuntime, Project};
use net::SessionConfig;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p12net-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("engine.toml"), "name = \"netdemo\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        r#"--!strict
function load()
  ent.new("a", 0, 0)
  ent.new("b", 1, 0)
end
function update(dt)
  local a = ent.each("a")[1]
  local b = ent.each("b")[1]
  if a then
    if input.down("right", 0) then
      ent.set(a, "v", (ent.get(a, "v") or 0) + 1)
    end
    if input.pressed("fire", 0) then
      ent.set(a, "v", (ent.get(a, "v") or 0) + 10)
    end
  end
  if b then
    if input.down("left", 1) then
      ent.set(b, "v", (ent.get(b, "v") or 0) + 1)
    end
    if input.pressed("fire", 1) then
      ent.set(b, "v", (ent.get(b, "v") or 0) + 10)
    end
  end
end
function draw()
  gfx.clear(0)
end
"#,
    )
    .unwrap();
    dir
}

#[test]
fn two_projects_over_udp_converge_with_real_rollback() {
    let root = scratch("sync");
    let room = [3u8; 32];
    let cfg = |id| {
        let mut c = SessionConfig::new(room, id, 2, 42);
        c.rollback_window = 8;
        c.checksum_interval = 4;
        c.heartbeat_interval = 1;
        c.timeout_ticks = 10;
        c
    };
    let mut a = NetRuntime::bind(
        "127.0.0.1:0".parse().unwrap(),
        cfg(0),
        Project::build(&root, 42).unwrap(),
    )
    .unwrap();
    let mut b = NetRuntime::bind(
        "127.0.0.1:0".parse().unwrap(),
        cfg(1),
        Project::build(&root, 42).unwrap(),
    )
    .unwrap();
    let a_addr = a.local_addr().unwrap();
    let b_addr = b.local_addr().unwrap();
    a.add_peer(1, b_addr).unwrap();
    b.add_peer(0, a_addr).unwrap();
    a.send_hello().unwrap();
    b.send_hello().unwrap();

    for tick in 0..30u64 {
        let on = tick % 6 < 3;
        let fire = tick % 7 == 1;
        a.project_mut().queue_input_for(0, "right", on);
        b.project_mut().queue_input_for(1, "left", on);
        if fire {
            a.project_mut().queue_input_for(0, "fire", true);
            b.project_mut().queue_input_for(1, "fire", true);
        } else {
            a.project_mut().queue_input_for(0, "fire", false);
            b.project_mut().queue_input_for(1, "fire", false);
        }
        a.tick().unwrap();
        b.tick().unwrap();
    }
    // Ticks de acomodação sem novas entradas para drenar os últimos datagramas.
    for _ in 0..12 {
        a.tick().unwrap();
        b.tick().unwrap();
    }
    assert_eq!(
        a.project().state_hash().unwrap(),
        b.project().state_hash().unwrap(),
        "estado dos dois peers deve convergir após rollback/rede"
    );
    assert_eq!(a.project().frame_hash, b.project().frame_hash);
    assert!(a.session().rollback_count > 0 || b.session().rollback_count > 0);
    // Snapshot/replay do peer continua determinístico após a sessão.
    let snap = a.project().snapshot().unwrap();
    let mut replay = Project::build(&root, 42).unwrap();
    replay.restore(&snap).unwrap();
    let mut a2 = Project::build(&root, 42).unwrap();
    a2.restore(&snap).unwrap();
    a2.run_frames(3).unwrap();
    replay.run_frames(3).unwrap();
    assert_eq!(a2.frame_hash, replay.frame_hash);
    assert_eq!(a2.state_hash().unwrap(), replay.state_hash().unwrap());
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn handshake_mismatch_and_unknown_peer_are_structured_errors() {
    let root = scratch("hs");
    let mut a = NetRuntime::bind(
        "127.0.0.1:0".parse().unwrap(),
        SessionConfig::new([8u8; 32], 0, 2, 1),
        Project::build(&root, 1).unwrap(),
    )
    .unwrap();
    let mut b = NetRuntime::bind(
        "127.0.0.1:0".parse().unwrap(),
        SessionConfig::new([8u8; 32], 1, 2, 2),
        Project::build(&root, 2).unwrap(),
    )
    .unwrap();
    let a_addr = a.local_addr().unwrap();
    let b_addr = b.local_addr().unwrap();
    a.add_peer(1, b_addr).unwrap();
    b.add_peer(0, a_addr).unwrap();
    a.send_hello().unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut err = None;
    while Instant::now() < deadline {
        match b.poll_incoming() {
            Ok(n) if n > 0 => break,
            Ok(_) => std::thread::yield_now(),
            Err(e) => {
                err = Some(e);
                break;
            }
        }
    }
    let err = err.expect("handshake divergente precisa falhar");
    assert_eq!(err.code, "E194");
    // Peer desconhecido também falha explícito.
    let mut c = NetRuntime::bind(
        "127.0.0.1:0".parse().unwrap(),
        SessionConfig::new([9u8; 32], 0, 2, 1),
        Project::build(&root, 1).unwrap(),
    )
    .unwrap();
    let raw = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let msg = net::NetMessage::Heartbeat { tick: 1 }.encode();
    let mut packet = vec![0u8; 7];
    packet[6] = 0;
    packet.extend_from_slice(&msg);
    raw.send_to(&packet, c.local_addr().unwrap()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut got = None;
    while Instant::now() < deadline {
        if let Err(e) = c.poll_incoming() {
            got = Some(e);
            break;
        }
        std::thread::yield_now();
    }
    assert_eq!(got.expect("peer desconhecido falha").code, "E192");
    let _: SocketAddr = a_addr;
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn engine_net_cli_two_processes_share_state_hash() {
    use std::process::Command;

    let root = scratch("cli");
    std::fs::write(
        root.join("engine.toml"),
        "name = \"netdemo\"\nfeatures = [\"net\"]\n",
    )
    .unwrap();
    let reserve = |port: u16| {
        let s = std::net::UdpSocket::bind(("127.0.0.1", port));
        s.is_ok()
    };
    let mut port0 = 45120u16;
    while !reserve(port0) {
        port0 += 1;
    }
    let mut port1 = port0 + 1;
    while !reserve(port1) {
        port1 += 1;
    }
    let bin = env!("CARGO_BIN_EXE_engine");
    let p0 = Command::new(bin)
        .current_dir(&root)
        .args([
            "net",
            "--player",
            "0",
            "--players",
            "2",
            "--bind",
            &format!("127.0.0.1:{port0}"),
            "--peer",
            &format!("1=127.0.0.1:{port1}"),
            "--frames",
            "5",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let p1 = Command::new(bin)
        .current_dir(&root)
        .args([
            "net",
            "--player",
            "1",
            "--players",
            "2",
            "--bind",
            &format!("127.0.0.1:{port1}"),
            "--peer",
            &format!("0=127.0.0.1:{port0}"),
            "--frames",
            "5",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let o0 = p0.wait_with_output().unwrap();
    let o1 = p1.wait_with_output().unwrap();
    assert!(
        o0.status.success(),
        "p0: {}",
        String::from_utf8_lossy(&o0.stderr)
    );
    assert!(
        o1.status.success(),
        "p1: {}",
        String::from_utf8_lossy(&o1.stderr)
    );
    let text0 = String::from_utf8_lossy(&o0.stdout);
    let text1 = String::from_utf8_lossy(&o1.stdout);
    assert!(text0.contains("state_hash"), "{text0}");
    fn line(t: &str) -> &str {
        t.lines().rev().find(|l| l.contains("net[1]")).unwrap()
    }
    let fields0: Vec<&str> = line(&text0).split(',').collect();
    let fields1: Vec<&str> = line(&text1).split(',').collect();
    assert_eq!(fields0[1], fields1[1], "players"); // colunas player,players,frames,frame_hash,state_hash,rollbacks
    assert_eq!(fields0[3], fields1[3], "frame_hash");
    assert_eq!(fields0[4], fields1[4], "state_hash");
    // plugin nativo aparece no CLI como habilitado.
    let list = Command::new(bin)
        .current_dir(&root)
        .args(["plugin", "list"])
        .output()
        .unwrap();
    assert!(list.status.success());
    let list_text = String::from_utf8_lossy(&list.stdout);
    assert!(
        list_text.contains("net_udp") && list_text.contains("net_session"),
        "{list_text}"
    );
    let _ = std::fs::remove_dir_all(&root);
    let _ = reserve(0);
}

#[test]
fn p2p_dht_bootstrap_discovers_and_connects_two_runtimes() {
    use app::P2pConfig;
    use net::{DhtNode, NatConfig};

    let root = scratch("p2p");
    let bootstrap = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 99, vec![]).unwrap();
    let bs_addr = bootstrap.local_addr().unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_t = stop.clone();
    let server = std::thread::spawn(move || {
        let mut node = bootstrap;
        while !stop_t.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = node.poll_once();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    let room = [0x77u8; 32];
    let run = |local_id: u8, root: PathBuf| {
        std::thread::spawn(move || -> Result<(u64, u64), String> {
            let config = SessionConfig::new(room, local_id, 2, 42);
            let project =
                Project::build(&root, 42).map_err(|e| format!("{}: {}", e.code, e.msg))?;
            let p2p = P2pConfig {
                room,
                bootstrap: vec![bs_addr],
                dht_bind: None,
                nat: NatConfig {
                    stun_servers: vec![],
                    relay: None,
                    punch_attempts: 5,
                    probe_timeout: std::time::Duration::from_millis(1000),
                },
                turn: None,
                ttl: std::time::Duration::from_secs(30),
                discovery_timeout: std::time::Duration::from_secs(3),
            };
            let mut rt = app::bind_p2p("127.0.0.1:0".parse().unwrap(), config, project, p2p)
                .map_err(|e| format!("{}: {}", e.code, e.msg))?;
            rt.send_hello().map_err(|e| e.msg)?;
            let deadline = Instant::now() + Duration::from_secs(3);
            while rt.handshaken_peers() < rt.peer_count() {
                rt.poll_incoming().map_err(|e| e.msg)?;
                if Instant::now() >= deadline {
                    return Err("handshake timeout".into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            for _ in 0..5 {
                rt.poll_incoming().map_err(|e| e.msg)?;
                rt.tick().map_err(|e| e.msg)?;
                std::thread::sleep(Duration::from_millis(16));
            }
            let settle = Instant::now() + Duration::from_millis(120);
            while Instant::now() < settle {
                rt.poll_incoming().map_err(|e| e.msg)?;
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok((
                rt.project().frame_hash,
                rt.project().state_hash().map_err(|e| e.msg)?,
            ))
        })
    };
    let h0 = run(0, root.clone());
    let h1 = run(1, root.clone());
    let r0 = h0.join().unwrap().unwrap();
    let r1 = h1.join().unwrap().unwrap();
    assert_eq!(r0.0, r1.0, "frame_hash P2P");
    assert_eq!(r0.1, r1.1, "state_hash P2P");
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    server.join().unwrap();
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn engine_net_cli_dht_bootstrap_discovers_peers_without_manual_peer_flags() {
    use net::DhtNode;
    use std::process::Command;

    let root = scratch("cli-dht");
    std::fs::write(
        root.join("engine.toml"),
        "name = \"netdemo\"\nfeatures = [\"net\"]\n",
    )
    .unwrap();
    let bootstrap = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 99, vec![]).unwrap();
    let bs = bootstrap.local_addr().unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_t = stop.clone();
    let server = std::thread::spawn(move || {
        let mut node = bootstrap;
        while !stop_t.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = node.poll_once();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    let mut port0 = 46200u16;
    while std::net::UdpSocket::bind(("127.0.0.1", port0)).is_err() {
        port0 += 1;
    }
    let mut port1 = port0 + 1;
    while std::net::UdpSocket::bind(("127.0.0.1", port1)).is_err() {
        port1 += 1;
    }
    let bin = env!("CARGO_BIN_EXE_engine");
    let bind0 = format!("127.0.0.1:{port0}");
    let bind1 = format!("127.0.0.1:{port1}");
    let bs_text = bs.to_string();
    let args0 = vec![
        "net",
        "--player",
        "0",
        "--players",
        "2",
        "--bind",
        &bind0,
        "--dht-bootstrap",
        &bs_text,
        "--frames",
        "4",
    ];
    let args1 = vec![
        "net",
        "--player",
        "1",
        "--players",
        "2",
        "--bind",
        &bind1,
        "--dht-bootstrap",
        &bs_text,
        "--frames",
        "4",
    ];
    let c0 = Command::new(bin)
        .current_dir(&root)
        .args(&args0)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let c1 = Command::new(bin)
        .current_dir(&root)
        .args(&args1)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let o0 = c0.wait_with_output().unwrap();
    let o1 = c1.wait_with_output().unwrap();
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        o0.status.success(),
        "p0: {}",
        String::from_utf8_lossy(&o0.stderr)
    );
    assert!(
        o1.status.success(),
        "p1: {}",
        String::from_utf8_lossy(&o1.stderr)
    );
    let t0 = String::from_utf8_lossy(&o0.stdout);
    let t1 = String::from_utf8_lossy(&o1.stdout);
    let line = |t: &str| {
        t.lines()
            .find(|l| l.contains("net[1]"))
            .unwrap()
            .split(',')
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    assert_eq!(line(&t0)[3], line(&t1)[3], "frame_hash DHT CLI");
    assert_eq!(line(&t0)[4], line(&t1)[4], "state_hash DHT CLI");
    server.join().unwrap();
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn p2p_runtime_falls_back_to_relay_when_direct_nat_is_unreachable() {
    use app::P2pConfig;
    use net::stun::{BINDING_REQUEST, build_binding_response};
    use net::{DhtNode, NatConfig, RelayServer};

    let root = scratch("p2p-relay");
    // Bootstrap DHT.
    let bootstrap = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 99, vec![]).unwrap();
    let bs = bootstrap.local_addr().unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_t = stop.clone();
    let dht_server = std::thread::spawn(move || {
        let mut node = bootstrap;
        while !stop_t.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = node.poll_once();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    // Relay UDP: faz fallback expl?cito.
    let relay = RelayServer::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let relay_addr = relay.local_addr().unwrap();
    let stop_r = stop.clone();
    let relay_server = std::thread::spawn(move || {
        let mut relay = relay;
        while !stop_r.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = relay.poll_once();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    // STUN falso responde um mapped addr inalcan??vel (for?a NAT/relay).
    let stun = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    stun.set_nonblocking(true).unwrap();
    let stun_addr = stun.local_addr().unwrap();
    let stop_s = stop.clone();
    let fake_mapped: SocketAddr = "127.0.0.1:1".parse().unwrap();
    let stun_server = std::thread::spawn(move || {
        let mut buf = [0u8; 256];
        while !stop_s.load(std::sync::atomic::Ordering::Relaxed) {
            match stun.recv_from(&mut buf) {
                Ok((len, from))
                    if len >= 20 && u16::from_be_bytes([buf[0], buf[1]]) == BINDING_REQUEST =>
                {
                    let mut txid = [0u8; 12];
                    txid.copy_from_slice(&buf[8..20]);
                    let _ = stun.send_to(&build_binding_response(&txid, fake_mapped), from);
                }
                _ => {}
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    let room = [0x78u8; 32];
    let run = |local_id: u8| {
        let root = root.clone();
        std::thread::spawn(move || -> Result<(u64, u64), String> {
            let config = SessionConfig::new(room, local_id, 2, 42);
            let project = Project::build(&root, 42).map_err(|e| e.msg)?;
            let p2p = P2pConfig {
                room,
                bootstrap: vec![bs],
                dht_bind: None,
                nat: NatConfig {
                    stun_servers: vec![stun_addr],
                    relay: Some(relay_addr),
                    punch_attempts: 2,
                    probe_timeout: std::time::Duration::from_millis(80),
                },
                turn: None,
                ttl: std::time::Duration::from_secs(30),
                discovery_timeout: std::time::Duration::from_secs(3),
            };
            let mut rt = app::bind_p2p("127.0.0.1:0".parse().unwrap(), config, project, p2p)
                .map_err(|e| format!("{}: {}", e.code, e.msg))?;
            rt.send_hello().map_err(|e| e.msg)?;
            let deadline = Instant::now() + Duration::from_secs(3);
            while rt.handshaken_peers() < rt.peer_count() {
                rt.poll_incoming().map_err(|e| e.msg)?;
                if Instant::now() >= deadline {
                    return Err("handshake timeout relay".into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            for _ in 0..4 {
                rt.poll_incoming().map_err(|e| e.msg)?;
                rt.tick().map_err(|e| e.msg)?;
                std::thread::sleep(Duration::from_millis(16));
            }
            let settle = Instant::now() + Duration::from_millis(120);
            while Instant::now() < settle {
                rt.poll_incoming().map_err(|e| e.msg)?;
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok((
                rt.project().frame_hash,
                rt.project().state_hash().map_err(|e| e.msg)?,
            ))
        })
    };
    let a = run(0);
    let b = run(1);
    let ra = a.join().unwrap().unwrap();
    let rb = b.join().unwrap().unwrap();
    assert_eq!(ra.0, rb.0, "frame_hash relay");
    assert_eq!(ra.1, rb.1, "state_hash relay");
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    dht_server.join().unwrap();
    relay_server.join().unwrap();
    stun_server.join().unwrap();
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn project_native_host_exposes_only_active_plugins_l0() {
    let root = scratch("native-host");
    std::fs::write(
        root.join("engine.toml"),
        "name = \"nh\"\nfeatures = [\"net\"]\n",
    )
    .unwrap();
    let project = Project::build(&root, 42).unwrap();
    let active = project.active_native_plugins();
    assert!(active.iter().any(|n| n == "net_udp"));
    assert!(active.iter().any(|n| n == "net_session"));
    assert!(!active.iter().any(|n| n == "math_q32"));
    let l0 = project.active_native_l0();
    assert!(
        l0.iter()
            .any(|(n, text)| n == "net_udp" && text.contains("# net_udp"))
    );
    assert!(!l0.iter().any(|(n, _)| n == "math_q32"));
    assert!(l0.iter().all(|(_, text)| !text.trim().is_empty()));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn p2p_runtime_falls_back_to_turn_with_long_term_auth() {
    use app::P2pConfig;
    use net::stun::{BINDING_REQUEST, build_binding_response};
    use net::{DhtNode, NatConfig, TurnConfig, TurnServer};

    let root = scratch("p2p-turn");
    let bootstrap = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 99, vec![]).unwrap();
    let bs = bootstrap.local_addr().unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_t = stop.clone();
    let dht_server = std::thread::spawn(move || {
        let mut node = bootstrap;
        while !stop_t.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = node.poll_once();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    let turn = TurnServer::bind(
        "127.0.0.1:0".parse().unwrap(),
        TurnConfig {
            realm: "genflust".into(),
            nonce: "nonce-runtime".into(),
            username: "peer".into(),
            password: "segredo".into(),
            lifetime_secs: 120,
        },
    )
    .unwrap();
    let turn_addr = turn.local_addr().unwrap();
    let stop_r = stop.clone();
    let turn_server = std::thread::spawn(move || {
        let mut turn = turn;
        while !stop_r.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = turn.poll_once();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    // STUN falso devolve mapped inalcan??vel; ICE direto falha e cai no TURN.
    let stun = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    stun.set_nonblocking(true).unwrap();
    let stun_addr = stun.local_addr().unwrap();
    let stop_s = stop.clone();
    let fake_mapped: SocketAddr = "127.0.0.1:1".parse().unwrap();
    let stun_server = std::thread::spawn(move || {
        let mut buf = [0u8; 256];
        while !stop_s.load(std::sync::atomic::Ordering::Relaxed) {
            match stun.recv_from(&mut buf) {
                Ok((len, from))
                    if len >= 20 && u16::from_be_bytes([buf[0], buf[1]]) == BINDING_REQUEST =>
                {
                    let mut txid = [0u8; 12];
                    txid.copy_from_slice(&buf[8..20]);
                    let _ = stun.send_to(&build_binding_response(&txid, fake_mapped), from);
                }
                _ => {}
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    let room = [0x79u8; 32];
    let run = |local_id: u8| {
        let root = root.clone();
        std::thread::spawn(move || -> Result<(u64, u64), String> {
            let config = SessionConfig::new(room, local_id, 2, 42);
            let project = Project::build(&root, 42).map_err(|e| e.msg)?;
            let p2p = P2pConfig {
                room,
                bootstrap: vec![bs],
                dht_bind: None,
                nat: NatConfig {
                    stun_servers: vec![stun_addr],
                    relay: None,
                    punch_attempts: 2,
                    probe_timeout: std::time::Duration::from_millis(80),
                },
                turn: Some(net::TurnClientConfig {
                    server: turn_addr,
                    username: "peer".into(),
                    password: "segredo".into(),
                    lifetime_secs: 120,
                }),
                ttl: std::time::Duration::from_secs(30),
                discovery_timeout: std::time::Duration::from_secs(3),
            };
            let mut rt = app::bind_p2p("127.0.0.1:0".parse().unwrap(), config, project, p2p)
                .map_err(|e| format!("{}: {}", e.code, e.msg))?;
            rt.send_hello().map_err(|e| e.msg)?;
            let deadline = Instant::now() + Duration::from_secs(4);
            while rt.handshaken_peers() < rt.peer_count() {
                rt.poll_incoming().map_err(|e| e.msg)?;
                if Instant::now() >= deadline {
                    return Err("handshake timeout turn".into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            for _ in 0..4 {
                rt.poll_incoming().map_err(|e| e.msg)?;
                rt.tick().map_err(|e| e.msg)?;
                std::thread::sleep(Duration::from_millis(16));
            }
            let settle = Instant::now() + Duration::from_millis(120);
            while Instant::now() < settle {
                rt.poll_incoming().map_err(|e| e.msg)?;
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok((
                rt.project().frame_hash,
                rt.project().state_hash().map_err(|e| e.msg)?,
            ))
        })
    };
    let a = run(0);
    let b = run(1);
    let ra = a.join().unwrap().unwrap();
    let rb = b.join().unwrap().unwrap();
    assert_eq!(ra.0, rb.0, "frame_hash turn");
    assert_eq!(ra.1, rb.1, "state_hash turn");
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    dht_server.join().unwrap();
    turn_server.join().unwrap();
    stun_server.join().unwrap();
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn p2p_three_peer_mesh_over_dht_and_ice_converges() {
    use app::P2pConfig;
    use net::{DhtNode, NatConfig};

    let root = scratch("p2p-mesh3");
    let bootstrap = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 99, vec![]).unwrap();
    let bs = bootstrap.local_addr().unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_t = stop.clone();
    let server = std::thread::spawn(move || {
        let mut node = bootstrap;
        while !stop_t.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = node.poll_once();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    let room = [0x7au8; 32];
    let run = |local_id: u8| {
        let root = root.clone();
        std::thread::spawn(move || -> Result<(u64, u64), String> {
            let config = SessionConfig::new(room, local_id, 3, 42);
            let project = Project::build(&root, 42).map_err(|e| e.msg)?;
            let p2p = P2pConfig {
                room,
                bootstrap: vec![bs],
                dht_bind: None,
                nat: NatConfig {
                    stun_servers: vec![],
                    relay: None,
                    punch_attempts: 4,
                    probe_timeout: std::time::Duration::from_millis(1200),
                },
                turn: None,
                ttl: std::time::Duration::from_secs(30),
                discovery_timeout: std::time::Duration::from_secs(3),
            };
            let mut rt = app::bind_p2p("127.0.0.1:0".parse().unwrap(), config, project, p2p)
                .map_err(|e| format!("{}: {}", e.code, e.msg))?;
            rt.send_hello().map_err(|e| e.msg)?;
            let deadline = Instant::now() + Duration::from_secs(4);
            while rt.handshaken_peers() < rt.peer_count() {
                rt.poll_incoming().map_err(|e| e.msg)?;
                if Instant::now() >= deadline {
                    return Err(format!(
                        "handshake timeout mesh3: {}/{}",
                        rt.handshaken_peers(),
                        rt.peer_count()
                    ));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            for _ in 0..4 {
                rt.poll_incoming().map_err(|e| e.msg)?;
                rt.tick().map_err(|e| e.msg)?;
                std::thread::sleep(Duration::from_millis(16));
            }
            let settle = Instant::now() + Duration::from_millis(120);
            while Instant::now() < settle {
                rt.poll_incoming().map_err(|e| e.msg)?;
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok((
                rt.project().frame_hash,
                rt.project().state_hash().map_err(|e| e.msg)?,
            ))
        })
    };
    let handles: Vec<_> = (0..3u8).map(run).collect();
    let results: Vec<_> = handles
        .into_iter()
        .map(|h| h.join().unwrap().unwrap())
        .collect();
    assert_eq!(results[0], results[1], "peer 0/1 mesh3");
    assert_eq!(results[1], results[2], "peer 1/2 mesh3");
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    server.join().unwrap();
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn engine_net_cli_accepts_turn_flags_and_rejects_missing_credentials() {
    use net::{DhtNode, TurnConfig, TurnServer};
    use std::process::Command;

    let root = scratch("cli-turn");
    std::fs::write(
        root.join("engine.toml"),
        "name = \"netdemo\"\nfeatures = [\"net\"]\n",
    )
    .unwrap();
    let bin = env!("CARGO_BIN_EXE_engine");
    // Sem --turn-user/--turn-pass: erro estruturado (sem fallback silencioso).
    let bad = Command::new(bin)
        .current_dir(&root)
        .args([
            "net",
            "--player",
            "0",
            "--players",
            "2",
            "--dht-bootstrap",
            "127.0.0.1:9",
            "--turn",
            "127.0.0.1:10",
        ])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("E190"));

    let bootstrap = DhtNode::bind("127.0.0.1:0".parse().unwrap(), 99, vec![]).unwrap();
    let bs = bootstrap.local_addr().unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_d = stop.clone();
    let dht_server = std::thread::spawn(move || {
        let mut node = bootstrap;
        while !stop_d.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = node.poll_once();
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let turn = TurnServer::bind(
        "127.0.0.1:0".parse().unwrap(),
        TurnConfig {
            realm: "genflust".into(),
            nonce: "nonce-cli".into(),
            username: "peer".into(),
            password: "segredo".into(),
            lifetime_secs: 120,
        },
    )
    .unwrap();
    let turn_addr = turn.local_addr().unwrap();
    let stop_t = stop.clone();
    let turn_server = std::thread::spawn(move || {
        let mut turn = turn;
        while !stop_t.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = turn.poll_once();
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let stun = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    stun.set_nonblocking(true).unwrap();
    let stun_addr = stun.local_addr().unwrap();
    let stop_s = stop.clone();
    let fake_mapped: SocketAddr = "127.0.0.1:1".parse().unwrap();
    let stun_server = std::thread::spawn(move || {
        let mut buf = [0u8; 256];
        while !stop_s.load(std::sync::atomic::Ordering::Relaxed) {
            if let Ok((len, from)) = stun.recv_from(&mut buf)
                && len >= 20
                && u16::from_be_bytes([buf[0], buf[1]]) == net::stun::BINDING_REQUEST
            {
                let mut txid = [0u8; 12];
                txid.copy_from_slice(&buf[8..20]);
                let _ = stun.send_to(&net::stun::build_binding_response(&txid, fake_mapped), from);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let mut port0 = 47100u16;
    while std::net::UdpSocket::bind(("127.0.0.1", port0)).is_err() {
        port0 += 1;
    }
    let mut port1 = port0 + 1;
    while std::net::UdpSocket::bind(("127.0.0.1", port1)).is_err() {
        port1 += 1;
    }
    let bind0 = format!("127.0.0.1:{port0}");
    let bind1 = format!("127.0.0.1:{port1}");
    let bs_text = bs.to_string();
    let turn_text = turn_addr.to_string();
    let stun_text = stun_addr.to_string();
    let common = [
        "--dht-bootstrap",
        &bs_text,
        "--stun",
        &stun_text,
        "--turn",
        &turn_text,
        "--turn-user",
        "peer",
        "--turn-pass",
        "segredo",
        "--frames",
        "4",
    ];
    let args0: Vec<String> = ["net", "--player", "0", "--players", "2", "--bind", &bind0]
        .iter()
        .map(|s| s.to_string())
        .chain(common.iter().map(|s| s.to_string()))
        .collect();
    let args1: Vec<String> = ["net", "--player", "1", "--players", "2", "--bind", &bind1]
        .iter()
        .map(|s| s.to_string())
        .chain(common.iter().map(|s| s.to_string()))
        .collect();
    let c0 = Command::new(bin)
        .current_dir(&root)
        .args(&args0)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let c1 = Command::new(bin)
        .current_dir(&root)
        .args(&args1)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let o0 = c0.wait_with_output().unwrap();
    let o1 = c1.wait_with_output().unwrap();
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        o0.status.success(),
        "p0: {}",
        String::from_utf8_lossy(&o0.stderr)
    );
    assert!(
        o1.status.success(),
        "p1: {}",
        String::from_utf8_lossy(&o1.stderr)
    );
    let t0 = String::from_utf8_lossy(&o0.stdout);
    let t1 = String::from_utf8_lossy(&o1.stdout);
    let line = |t: &str| {
        t.lines()
            .find(|l| l.contains("net[1]"))
            .unwrap()
            .split(',')
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    assert_eq!(line(&t0)[3], line(&t1)[3], "frame_hash TURN CLI");
    assert_eq!(line(&t0)[4], line(&t1)[4], "state_hash TURN CLI");
    dht_server.join().unwrap();
    turn_server.join().unwrap();
    stun_server.join().unwrap();
    std::fs::remove_dir_all(&root).ok();
}
