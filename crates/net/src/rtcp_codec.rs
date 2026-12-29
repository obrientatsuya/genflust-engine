//! Codec bin?rio de compound packets RTCP (ENG-12-09).

use super::*;

fn push_packet(pt: u8, count: u8, body: &[u8], out: &mut Vec<u8>) -> Result<(), RtcpError> {
    let total = 4 + body.len();
    if !total.is_multiple_of(4) {
        return Err(RtcpError::Malformed);
    }
    let words = total / 4;
    if words == 0 || words > 0x1_0000 {
        return Err(RtcpError::Malformed);
    }
    if out.len() + total > MAX_RTCP_BYTES {
        return Err(RtcpError::TooLarge);
    }
    out.push((RTCP_VERSION << 6) | (count & 0x1f));
    out.push(pt);
    out.extend_from_slice(&((words - 1) as u16).to_be_bytes());
    out.extend_from_slice(body);
    Ok(())
}

impl RtcpCompound {
    pub fn encode(&self) -> Result<Vec<u8>, RtcpError> {
        if self.packets.is_empty() {
            return Err(RtcpError::Malformed);
        }
        let mut out = Vec::new();
        for packet in &self.packets {
            match packet {
                RtcpPacket::SenderReport { sender, reports } => {
                    if reports.len() > 31 {
                        return Err(RtcpError::Malformed);
                    }
                    let mut body = Vec::with_capacity(24 + reports.len() * 24);
                    body.extend_from_slice(&sender.ssrc.to_be_bytes());
                    body.extend_from_slice(&sender.ntp_msw.to_be_bytes());
                    body.extend_from_slice(&sender.ntp_lsw.to_be_bytes());
                    body.extend_from_slice(&sender.rtp_timestamp.to_be_bytes());
                    body.extend_from_slice(&sender.packet_count.to_be_bytes());
                    body.extend_from_slice(&sender.octet_count.to_be_bytes());
                    for block in reports {
                        report_block(block, &mut body);
                    }
                    push_packet(PT_SR, reports.len() as u8, &body, &mut out)?;
                }
                RtcpPacket::ReceiverReport { ssrc, reports } => {
                    if reports.len() > 31 {
                        return Err(RtcpError::Malformed);
                    }
                    let mut body = Vec::with_capacity(4 + reports.len() * 24);
                    body.extend_from_slice(&ssrc.to_be_bytes());
                    for block in reports {
                        report_block(block, &mut body);
                    }
                    push_packet(PT_RR, reports.len() as u8, &body, &mut out)?;
                }
                RtcpPacket::Bye { ssrcs, reason } => {
                    if ssrcs.is_empty() || ssrcs.len() > 31 {
                        return Err(RtcpError::Malformed);
                    }
                    let mut body = Vec::with_capacity(ssrcs.len() * 4 + 4);
                    for ssrc in ssrcs {
                        body.extend_from_slice(&ssrc.to_be_bytes());
                    }
                    if let Some(reason) = reason {
                        let bytes = reason.as_bytes();
                        if bytes.len() > 255 {
                            return Err(RtcpError::Malformed);
                        }
                        body.push(bytes.len() as u8);
                        body.extend_from_slice(bytes);
                        while !body.len().is_multiple_of(4) {
                            body.push(0);
                        }
                    }
                    push_packet(PT_BYE, ssrcs.len() as u8, &body, &mut out)?;
                }
                RtcpPacket::App {
                    subtype,
                    ssrc,
                    name,
                    data,
                } => {
                    if *subtype > 31 {
                        return Err(RtcpError::Malformed);
                    }
                    let mut body = Vec::with_capacity(8 + data.len() + 3);
                    body.extend_from_slice(&ssrc.to_be_bytes());
                    body.extend_from_slice(name);
                    body.extend_from_slice(data);
                    while !body.len().is_multiple_of(4) {
                        body.push(0);
                    }
                    push_packet(PT_APP, *subtype, &body, &mut out)?;
                }
            }
        }
        Ok(out)
    }

    pub fn decode(buf: &[u8]) -> Result<Self, RtcpError> {
        if buf.is_empty() || buf.len() > MAX_RTCP_BYTES {
            return Err(if buf.is_empty() {
                RtcpError::Malformed
            } else {
                RtcpError::TooLarge
            });
        }
        let mut packets = Vec::new();
        let mut pos = 0usize;
        while pos < buf.len() {
            if pos + 4 > buf.len() {
                return Err(RtcpError::Malformed);
            }
            if buf[pos] >> 6 != RTCP_VERSION {
                return Err(RtcpError::UnsupportedVersion);
            }
            let padding = buf[pos] & 0x20 != 0;
            let count = buf[pos] & 0x1f;
            let pt = buf[pos + 1];
            let words = usize::from(u16::from_be_bytes([buf[pos + 2], buf[pos + 3]])) + 1;
            let len = words.checked_mul(4).ok_or(RtcpError::Malformed)?;
            if !(4..=MAX_RTCP_BYTES).contains(&len) || pos + len > buf.len() {
                return Err(RtcpError::Malformed);
            }
            let mut packet_end = pos + len;
            if padding {
                let pad = usize::from(buf[packet_end - 1]);
                if pad == 0 || pad > len - 4 {
                    return Err(RtcpError::BadPadding);
                }
                packet_end -= pad;
            }
            let body = &buf[pos + 4..packet_end];
            packets.push(parse_packet(pt, count, body)?);
            pos += len;
        }
        Ok(Self { packets })
    }
}

fn parse_packet(pt: u8, count: u8, body: &[u8]) -> Result<RtcpPacket, RtcpError> {
    match pt {
        PT_SR => {
            if body.len() != 24 + usize::from(count) * 24 {
                return Err(RtcpError::Malformed);
            }
            let sender = SenderInfo {
                ssrc: u32::from_be_bytes([body[0], body[1], body[2], body[3]]),
                ntp_msw: u32::from_be_bytes([body[4], body[5], body[6], body[7]]),
                ntp_lsw: u32::from_be_bytes([body[8], body[9], body[10], body[11]]),
                rtp_timestamp: u32::from_be_bytes([body[12], body[13], body[14], body[15]]),
                packet_count: u32::from_be_bytes([body[16], body[17], body[18], body[19]]),
                octet_count: u32::from_be_bytes([body[20], body[21], body[22], body[23]]),
            };
            let mut reports = Vec::with_capacity(usize::from(count));
            for i in 0..usize::from(count) {
                let start = 24 + i * 24;
                reports.push(parse_report_block(&body[start..start + 24])?);
            }
            Ok(RtcpPacket::SenderReport { sender, reports })
        }
        PT_RR => {
            if body.len() != 4 + usize::from(count) * 24 {
                return Err(RtcpError::Malformed);
            }
            let ssrc = u32::from_be_bytes([body[0], body[1], body[2], body[3]]);
            let mut reports = Vec::with_capacity(usize::from(count));
            for i in 0..usize::from(count) {
                let start = 4 + i * 24;
                reports.push(parse_report_block(&body[start..start + 24])?);
            }
            Ok(RtcpPacket::ReceiverReport { ssrc, reports })
        }
        PT_BYE => {
            if count == 0 || body.len() < usize::from(count) * 4 {
                return Err(RtcpError::Malformed);
            }
            let mut ssrcs = Vec::with_capacity(usize::from(count));
            for i in 0..usize::from(count) {
                let start = i * 4;
                ssrcs.push(u32::from_be_bytes([
                    body[start],
                    body[start + 1],
                    body[start + 2],
                    body[start + 3],
                ]));
            }
            let rest = &body[usize::from(count) * 4..];
            let reason = if rest.is_empty() {
                None
            } else {
                let rlen = usize::from(rest[0]);
                if 1 + rlen > rest.len() {
                    return Err(RtcpError::Malformed);
                }
                let text =
                    std::str::from_utf8(&rest[1..1 + rlen]).map_err(|_| RtcpError::Malformed)?;
                Some(text.to_string())
            };
            Ok(RtcpPacket::Bye { ssrcs, reason })
        }
        PT_APP => {
            if body.len() < 8 {
                return Err(RtcpError::Malformed);
            }
            let ssrc = u32::from_be_bytes([body[0], body[1], body[2], body[3]]);
            let name = [body[4], body[5], body[6], body[7]];
            Ok(RtcpPacket::App {
                subtype: count,
                ssrc,
                name,
                data: body[8..].to_vec(),
            })
        }
        other => Err(RtcpError::UnsupportedPacketType(other)),
    }
}
