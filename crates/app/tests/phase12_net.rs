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
