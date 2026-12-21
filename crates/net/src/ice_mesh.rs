//! ICE mesh multi-peer (ENG-12-09): conduz vários `IceAgent` simultaneamente
//! no mesmo socket UDP, despachando STUN Binding requests/responses por
//! credenciais/txid e mantendo fallback relay por peer.

use std::collections::BTreeMap;
use std::io;
use std::time::Instant;

use super::*;
use crate::nat::{NatConfig, NatError, NatRoute};
use crate::stun::{MAGIC_COOKIE, StunError};
use crate::stun_ice::{BINDING_ERROR, BINDING_REQUEST, BINDING_SUCCESS};

fn peek(buf: &[u8]) -> Result<(u16, [u8; 12], Option<String>), StunError> {
    if buf.len() < 20 {
        return Err(StunError::Malformed);
    }
    let msg_type = u16::from_be_bytes([buf[0], buf[1]]);
    let len = u16::from_be_bytes([buf[2], buf[3]]) as usize;
    if 20 + len > buf.len() || u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) != MAGIC_COOKIE
    {
        return Err(StunError::Malformed);
    }
    let mut txid = [0u8; 12];
    txid.copy_from_slice(&buf[8..20]);
    let end = 20 + len;
    let mut pos = 20usize;
    let mut username = None;
    while pos + 4 <= end {
        let kind = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
        let alen = u16::from_be_bytes([buf[pos + 2], buf[pos + 3]]) as usize;
        let start = pos + 4;
        let finish = start + alen;
        if finish > end {
            return Err(StunError::Malformed);
        }
        if kind == 0x0006 {
            username = std::str::from_utf8(&buf[start..finish])
                .ok()
                .map(str::to_string);
        }
        pos = finish;
        while !pos.is_multiple_of(4) {
            pos += 1;
        }
    }
    Ok((msg_type, txid, username))
}

fn mark_resolved(agents: &mut BTreeMap<u8, IceAgent>, resolved: &mut BTreeMap<u8, NatRoute>) {
    for (id, agent) in agents.iter() {
        if resolved.contains_key(id) {
            continue;
        }
        if let Some(sel) = agent.selected
            && sel.nominated
        {
            resolved.insert(*id, NatRoute::Direct(sel.remote.addr));
        }
    }
}

/// Conecta todos os peers em paralelo no mesmo socket (mesh ICE).
pub fn connect_mesh(
    socket: &dyn PacketSocket,
    agents: &mut BTreeMap<u8, IceAgent>,
    token: u32,
    config: &NatConfig,
) -> Result<BTreeMap<u8, NatRoute>, NatError> {
    if agents.is_empty() {
        return Ok(BTreeMap::new());
    }
    for agent in agents.values_mut() {
        agent.ensure_pairs(socket)?;
    }
    let deadline = Instant::now() + config.probe_timeout;
    let max_attempts = config.punch_attempts.clamp(1, 4) as u8;
    let mut resolved = BTreeMap::new();
    let mut buf = [0u8; 1500];
    loop {
        let now = Instant::now();
        for (id, agent) in agents.iter_mut() {
            if resolved.contains_key(id) {
                continue;
            }
            agent.step_checks(socket, now, max_attempts)?;
        }
        mark_resolved(agents, &mut resolved);
        if resolved.len() == agents.len() || now >= deadline {
            break;
        }
        match socket.recv_from(&mut buf) {
            Ok((len, from)) => {
                let Ok((msg_type, txid, username)) = peek(&buf[..len]) else {
                    continue;
                };
                let target = match msg_type {
                    BINDING_REQUEST => username.as_deref().and_then(|u| {
                        let (local, remote) = u.split_once(':')?;
                        agents.iter().find_map(|(id, agent)| {
                            (agent.local_creds.ufrag == local
                                && agent
                                    .remote_creds
                                    .as_ref()
                                    .is_some_and(|c| c.ufrag == remote))
                            .then_some(*id)
                        })
                    }),
                    BINDING_SUCCESS | BINDING_ERROR => agents.iter().find_map(|(id, agent)| {
                        agent
                            .pairs
                            .iter()
                            .any(|p| p.txid == Some(txid))
                            .then_some(*id)
                    }),
                    _ => None,
                };
                let Some(id) = target else {
                    continue;
                };
                let Some(agent) = agents.get_mut(&id) else {
                    continue;
                };
                let Some(creds) = agent.remote_creds.clone() else {
                    continue;
                };
                let selected = agent.handle_packet(socket, &buf[..len], from, &creds)?;
                if selected && let Some(sel) = agent.selected {
                    resolved.insert(id, NatRoute::Direct(sel.remote.addr));
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::ConnectionReset
                ) =>
            {
                std::thread::yield_now();
            }
            Err(e) => return Err(NatError::Io(e.to_string())),
        }
    }
    mark_resolved(agents, &mut resolved);
    for (id, agent) in agents.iter_mut() {
        if resolved.contains_key(id) {
            continue;
        }
        let route = agent.relay_route(socket, token, config)?;
        resolved.insert(*id, route);
    }
    Ok(resolved)
}
