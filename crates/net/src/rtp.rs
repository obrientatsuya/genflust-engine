//! RTP subset (RFC 3550, ENG-12-09): header fixo V=2 com marker/payload type,
//! sequence, timestamp, SSRC, lista CSRC e padding; sem extensões de header.
//! Codec bounds-checked, determinístico, para multiplexar com RTCP no mesmo
//! datagrama ICE/TURN (RFC 5761).

pub const RTP_VERSION: u8 = 2;
pub const MAX_RTP_BYTES: usize = 1200;
pub const MAX_CSRCS: usize = 15;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RtpError {
    TooLarge,
    Malformed,
    UnsupportedVersion,
    UnsupportedExtension,
    BadPadding,
    PayloadTypeConflict(u8),
}

impl std::fmt::Display for RtpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for RtpError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtpHeader {
    pub marker: bool,
    pub payload_type: u8,
    pub sequence: u16,
    pub timestamp: u32,
    pub ssrc: u32,
    pub csrcs: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtpPacket {
    pub header: RtpHeader,
    pub payload: Vec<u8>,
}

impl RtpPacket {
    pub fn encode(&self) -> Result<Vec<u8>, RtpError> {
        validate_mux_payload_type(self.header.payload_type)?;
        if self.header.csrcs.len() > MAX_CSRCS {
            return Err(RtpError::Malformed);
        }
        let header_len = 12 + self.header.csrcs.len() * 4;
        if header_len + self.payload.len() > MAX_RTP_BYTES {
            return Err(RtpError::TooLarge);
        }
        let mut out = Vec::with_capacity(header_len + self.payload.len());
        out.push((RTP_VERSION << 6) | self.header.csrcs.len() as u8);
        out.push((u8::from(self.header.marker) << 7) | (self.header.payload_type & 0x7f));
        out.extend_from_slice(&self.header.sequence.to_be_bytes());
        out.extend_from_slice(&self.header.timestamp.to_be_bytes());
        out.extend_from_slice(&self.header.ssrc.to_be_bytes());
        for csrc in &self.header.csrcs {
            out.extend_from_slice(&csrc.to_be_bytes());
        }
        out.extend_from_slice(&self.payload);
        Ok(out)
    }

    pub fn decode(buf: &[u8]) -> Result<Self, RtpError> {
        if buf.len() > MAX_RTP_BYTES {
            return Err(RtpError::TooLarge);
        }
        if buf.len() < 12 {
            return Err(RtpError::Malformed);
        }
        let version = buf[0] >> 6;
        if version != RTP_VERSION {
            return Err(RtpError::UnsupportedVersion);
        }
        let padding = buf[0] & 0x20 != 0;
        let extension = buf[0] & 0x10 != 0;
        if extension {
            return Err(RtpError::UnsupportedExtension);
        }
        let cc = usize::from(buf[0] & 0x0f);
        let header_len = 12 + cc * 4;
        if buf.len() < header_len {
            return Err(RtpError::Malformed);
        }
        let mut csrcs = Vec::with_capacity(cc);
        for i in 0..cc {
            let pos = 12 + i * 4;
            csrcs.push(u32::from_be_bytes([
                buf[pos],
                buf[pos + 1],
                buf[pos + 2],
                buf[pos + 3],
            ]));
        }
        let payload_type = buf[1] & 0x7f;
        let marker = buf[1] & 0x80 != 0;
        let mut end = buf.len();
        if padding {
            let pad = usize::from(*buf.last().ok_or(RtpError::BadPadding)?);
            if pad == 0 || header_len + pad > buf.len() {
                return Err(RtpError::BadPadding);
            }
            end -= pad;
        }
        Ok(Self {
            header: RtpHeader {
                marker,
                payload_type,
                sequence: u16::from_be_bytes([buf[2], buf[3]]),
                timestamp: u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]),
                ssrc: u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]),
                csrcs,
            },
            payload: buf[header_len..end].to_vec(),
        })
    }
}

/// RFC 5761: PTs 64..=95 colidem com a faixa RTCP 192..=223 quando M=1.
pub fn validate_mux_payload_type(payload_type: u8) -> Result<u8, RtpError> {
    if payload_type > 127 {
        return Err(RtpError::Malformed);
    }
    if (64..=95).contains(&payload_type) {
        return Err(RtpError::PayloadTypeConflict(payload_type));
    }
    Ok(payload_type)
}
