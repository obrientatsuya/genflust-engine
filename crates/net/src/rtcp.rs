//! RTCP subset (RFC 3550, ENG-12-09): pacotes SR/RR/BYE/APP em compound
//! packet, com padding, bounds-check e mux RTP/RTCP (RFC 5761) para o mesmo
//! datagrama ICE/TURN. Sem SDES/XR/RTP header extensions.

use crate::rtp::{RtpError, RtpPacket};

pub const RTCP_VERSION: u8 = 2;
pub const MAX_RTCP_BYTES: usize = 1200;
pub const PT_SR: u8 = 200;
pub const PT_RR: u8 = 201;
pub const PT_BYE: u8 = 203;
pub const PT_APP: u8 = 204;
pub const RTCP_PT_MIN: u8 = 192;
pub const RTCP_PT_MAX: u8 = 223;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RtcpError {
    TooLarge,
    Malformed,
    UnsupportedVersion,
    UnsupportedPacketType(u8),
    BadPadding,
    Rtp(RtpError),
}

impl std::fmt::Display for RtcpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for RtcpError {}

impl From<RtpError> for RtcpError {
    fn from(value: RtpError) -> Self {
        Self::Rtp(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportBlock {
    pub ssrc: u32,
    pub fraction_lost: u8,
    pub cumulative_lost: i32,
    pub highest_seq: u32,
    pub jitter: u32,
    pub lsr: u32,
    pub dlsr: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SenderInfo {
    pub ssrc: u32,
    pub ntp_msw: u32,
    pub ntp_lsw: u32,
    pub rtp_timestamp: u32,
    pub packet_count: u32,
    pub octet_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RtcpPacket {
    SenderReport {
        sender: SenderInfo,
        reports: Vec<ReportBlock>,
    },
    ReceiverReport {
        ssrc: u32,
        reports: Vec<ReportBlock>,
    },
    Bye {
        ssrcs: Vec<u32>,
        reason: Option<String>,
    },
    App {
        subtype: u8,
        ssrc: u32,
        name: [u8; 4],
        data: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtcpCompound {
    pub packets: Vec<RtcpPacket>,
}

fn report_block(block: &ReportBlock, out: &mut Vec<u8>) {
    out.extend_from_slice(&block.ssrc.to_be_bytes());
    out.push(block.fraction_lost);
    let lost = (block.cumulative_lost as u32) & 0x00ff_ffff;
    out.extend_from_slice(&lost.to_be_bytes()[1..]);
    out.extend_from_slice(&block.highest_seq.to_be_bytes());
    out.extend_from_slice(&block.jitter.to_be_bytes());
    out.extend_from_slice(&block.lsr.to_be_bytes());
    out.extend_from_slice(&block.dlsr.to_be_bytes());
}

fn parse_report_block(data: &[u8]) -> Result<ReportBlock, RtcpError> {
    if data.len() < 24 {
        return Err(RtcpError::Malformed);
    }
    let lost = (u32::from(data[5]) << 16) | (u32::from(data[6]) << 8) | u32::from(data[7]);
    let cumulative = if lost & 0x0080_0000 != 0 {
        (lost | 0xff00_0000) as i32
    } else {
        lost as i32
    };
    Ok(ReportBlock {
        ssrc: u32::from_be_bytes([data[0], data[1], data[2], data[3]]),
        fraction_lost: data[4],
        cumulative_lost: cumulative,
        highest_seq: u32::from_be_bytes([data[8], data[9], data[10], data[11]]),
        jitter: u32::from_be_bytes([data[12], data[13], data[14], data[15]]),
        lsr: u32::from_be_bytes([data[16], data[17], data[18], data[19]]),
        dlsr: u32::from_be_bytes([data[20], data[21], data[22], data[23]]),
    })
}

/// RFC 5761: RTCP no mesmo socket é identificado por V=2 e PT 192..=223.
pub fn is_rtcp(buf: &[u8]) -> bool {
    buf.len() >= 4 && buf[0] >> 6 == RTCP_VERSION && (RTCP_PT_MIN..=RTCP_PT_MAX).contains(&buf[1])
}

#[path = "rtcp_codec.rs"]
mod codec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaDatagram {
    Rtcp(RtcpCompound),
    Rtp(RtpPacket),
}

/// Demux RTP/RTCP multiplexado no mesmo datagrama ICE/TURN.
pub fn demux(buf: &[u8]) -> Result<MediaDatagram, RtcpError> {
    if is_rtcp(buf) {
        Ok(MediaDatagram::Rtcp(RtcpCompound::decode(buf)?))
    } else {
        Ok(MediaDatagram::Rtp(RtpPacket::decode(buf)?))
    }
}

#[cfg(test)]
#[path = "rtcp_tests.rs"]
mod tests;
