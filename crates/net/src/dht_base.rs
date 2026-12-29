//! Helpers binários do DHT (endereço IP/porta e Reader bounds-checked).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

pub(crate) fn put_opt_addr(out: &mut Vec<u8>, addr: Option<SocketAddr>) {
    match addr {
        Some(addr) => {
            out.push(1);
            put_addr(out, addr);
        }
        None => out.push(0),
    }
}

pub(crate) fn put_short_str(out: &mut Vec<u8>, value: &str) {
    let bytes = value.as_bytes();
    let len = bytes.len().min(64);
    out.push(len as u8);
    out.extend_from_slice(&bytes[..len]);
}

pub(crate) fn put_addr(out: &mut Vec<u8>, addr: SocketAddr) {
    match addr.ip() {
        IpAddr::V4(ip) => {
            out.push(4);
            out.extend_from_slice(&ip.octets());
        }
        IpAddr::V6(ip) => {
            out.push(6);
            out.extend_from_slice(&ip.octets());
        }
    }
    out.extend_from_slice(&addr.port().to_be_bytes());
}

pub(crate) fn take_addr(r: &mut Reader<'_>) -> Result<SocketAddr, &'static str> {
    let kind = r.u8()?;
    let ip = match kind {
        4 => {
            let mut b = [0u8; 4];
            b.copy_from_slice(r.take(4)?);
            IpAddr::V4(Ipv4Addr::from(b))
        }
        6 => {
            let mut b = [0u8; 16];
            b.copy_from_slice(r.take(16)?);
            IpAddr::V6(Ipv6Addr::from(b))
        }
        _ => return Err("ip kind"),
    };
    let port = u16::from_be_bytes([r.u8()?, r.u8()?]);
    Ok(SocketAddr::new(ip, port))
}

pub(crate) struct Reader<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) pos: usize,
}

impl Reader<'_> {
    pub(crate) fn take(&mut self, n: usize) -> Result<&[u8], &'static str> {
        let end = self.pos.checked_add(n).ok_or("size")?;
        if end > self.bytes.len() {
            return Err("truncated");
        }
        let out = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(out)
    }
    pub(crate) fn u8(&mut self) -> Result<u8, &'static str> {
        Ok(self.take(1)?[0])
    }
    pub(crate) fn u64(&mut self) -> Result<u64, &'static str> {
        let mut b = [0u8; 8];
        b.copy_from_slice(self.take(8)?);
        Ok(u64::from_le_bytes(b))
    }
    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], &'static str> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }
    pub(crate) fn room(&mut self) -> Result<[u8; 32], &'static str> {
        self.array::<32>()
    }
    pub(crate) fn small_str(&mut self) -> Result<String, &'static str> {
        let len = self.u8()? as usize;
        if len > 64 {
            return Err("string dht longa");
        }
        Ok(std::str::from_utf8(self.take(len)?)
            .map_err(|_| "utf8 dht")?
            .to_string())
    }
    pub(crate) fn opt_addr(&mut self) -> Result<Option<SocketAddr>, &'static str> {
        match self.u8()? {
            0 => Ok(None),
            1 => Ok(Some(take_addr(self)?)),
            _ => Err("flag relay"),
        }
    }
    pub(crate) fn record(&mut self) -> Result<crate::dht_codec::RoomRecord, &'static str> {
        Ok(crate::dht_codec::RoomRecord {
            addr: take_addr(self)?,
            player: self.u8()?,
            ttl_ms: {
                let t = self.take(4)?;
                u32::from_le_bytes([t[0], t[1], t[2], t[3]])
            },
            public_key: self.array::<32>()?,
            signature: self.array::<64>()?,
            ice_ufrag: self.small_str()?,
            ice_pwd: self.small_str()?,
            relay_addr: self.opt_addr()?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DhtError {
    Io(String),
    Offline,
    Malformed(String),
}

impl std::fmt::Display for DhtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for DhtError {}

impl From<std::io::Error> for DhtError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value.to_string())
    }
}
