//! Binary decoder for AssetMeta (split from meta_bin.rs for R1).
use api::EngineError;

use crate::meta::{
    Animation, AssetMeta, Layer, LoopMode, Ramp, Slice, Socket, TilesetMeta, TimelineTag,
};

fn bad(msg: &str) -> EngineError {
    EngineError::new(
        "E178",
        format!("metadados bin?rios de asset inv?lidos: {msg}"),
        "reconstrua o pak com engine build",
    )
}

fn mode_from(v: u8) -> Result<LoopMode, EngineError> {
    match v {
        0 => Ok(LoopMode::Forward),
        1 => Ok(LoopMode::PingPong),
        2 => Ok(LoopMode::Once),
        _ => Err(bad("loop mode")),
    }
}

struct R<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> R<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], EngineError> {
        let end = self.p.checked_add(n).ok_or_else(|| bad("overflow"))?;
        let out = self.b.get(self.p..end).ok_or_else(|| bad("truncado"))?;
        self.p = end;
        Ok(out)
    }
    fn u8(&mut self) -> Result<u8, EngineError> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, EngineError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn f32(&mut self) -> Result<f32, EngineError> {
        Ok(f32::from_bits(self.u32()?))
    }
    fn str(&mut self) -> Result<String, EngineError> {
        let len = self.u32()? as usize;
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes)
            .map(str::to_string)
            .map_err(|_| bad("utf-8"))
    }
    fn opt_u32(&mut self) -> Result<Option<u32>, EngineError> {
        match self.u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.u32()?)),
            _ => Err(bad("opção u32")),
        }
    }
    fn count(&mut self, max: usize) -> Result<usize, EngineError> {
        let n = self.u32()? as usize;
        if n > max {
            return Err(bad("contagem excede limite"));
        }
        Ok(n)
    }
}

pub fn decode(bytes: &[u8]) -> Result<AssetMeta, EngineError> {
    let mut r = R { b: bytes, p: 0 };
    if r.take(4)? != b"GMET" || r.u8()? != 1 {
        return Err(bad("magic/versão"));
    }
    let frames = r.u32()?;
    let fps = r.u32()?;
    let pivot = match r.count(4)? {
        0 => None,
        2 => Some([r.f32()?, r.f32()?]),
        _ => return Err(bad("pivot")),
    };
    let hitbox = match r.count(8)? {
        0 => None,
        4 => Some([r.f32()?, r.f32()?, r.f32()?, r.f32()?]),
        _ => return Err(bad("hitbox")),
    };
    let mut tags = Vec::new();
    for _ in 0..r.count(4096)? {
        tags.push(r.str()?);
    }
    let mut animations = Vec::new();
    for _ in 0..r.count(4096)? {
        animations.push(Animation {
            name: r.str()?,
            from: r.u32()?,
            to: r.u32()?,
            fps: r.u32()?,
            mode: mode_from(r.u8()?)?,
        });
    }
    let mut layers = Vec::new();
    for _ in 0..r.count(4096)? {
        layers.push(Layer {
            name: r.str()?,
            visible: r.u8()? != 0,
        });
    }
    let mut sockets = Vec::new();
    for _ in 0..r.count(4096)? {
        sockets.push(Socket {
            name: r.str()?,
            x: r.f32()?,
            y: r.f32()?,
        });
    }
    let mut slices = Vec::new();
    for _ in 0..r.count(4096)? {
        slices.push(Slice {
            name: r.str()?,
            x: r.u32()?,
            y: r.u32()?,
            w: r.u32()?,
            h: r.u32()?,
            margin: [r.u32()?, r.u32()?, r.u32()?, r.u32()?],
        });
    }
    let mut ramps = Vec::new();
    for _ in 0..r.count(4096)? {
        let name = r.str()?;
        let n = r.count(4096)?;
        let colors = r.take(n)?.to_vec();
        ramps.push(Ramp { name, colors });
    }
    let mut timeline = Vec::new();
    for _ in 0..r.count(4096)? {
        timeline.push(TimelineTag {
            name: r.str()?,
            from: r.u32()?,
            to: r.u32()?,
            mode: mode_from(r.u8()?)?,
        });
    }
    let mut frame_durations = Vec::new();
    for _ in 0..r.count(4096)? {
        frame_durations.push(r.u32()?);
    }
    let tileset = match r.u8()? {
        0 => None,
        1 => Some(TilesetMeta {
            tile_width: r.u32()?,
            tile_height: r.u32()?,
            margin_x: r.u32()?,
            margin_y: r.u32()?,
            spacing: r.u32()?,
            first_index: r.u32()?,
        }),
        _ => return Err(bad("tileset")),
    };
    let frame_width = r.opt_u32()?;
    let frame_height = r.opt_u32()?;
    let image_hash = match r.u8()? {
        0 => None,
        1 => Some(r.str()?),
        _ => return Err(bad("image_hash")),
    };
    if r.p != bytes.len() {
        return Err(bad("bytes sobrando"));
    }
    Ok(AssetMeta {
        frames,
        fps,
        pivot,
        hitbox,
        tags,
        animations,
        layers,
        sockets,
        slices,
        ramps,
        timeline,
        frame_durations,
        tileset,
        frame_width,
        frame_height,
        image_hash,
    })
}
