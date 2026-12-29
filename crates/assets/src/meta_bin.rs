//! Compact binary encoding of `AssetMeta` for `.pak` asset metadata (ENG-10-01-
//! S03 / ENG-10-02): derived from sidecars at build time, no TOML parse at
//! runtime. Decoder validates bounds and fails with E178.
use crate::meta::{AssetMeta, LoopMode};
#[path = "meta_bin_read.rs"]
mod read;
pub use read::decode;

struct W(Vec<u8>);

impl W {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn str(&mut self, s: &str) {
        self.u32(s.len() as u32);
        self.0.extend_from_slice(s.as_bytes());
    }
    fn opt_str(&mut self, s: &Option<String>) {
        match s {
            Some(v) => {
                self.u8(1);
                self.str(v);
            }
            None => self.u8(0),
        }
    }
}

fn mode_u8(m: LoopMode) -> u8 {
    match m {
        LoopMode::Forward => 0,
        LoopMode::PingPong => 1,
        LoopMode::Once => 2,
    }
}

pub fn encode(meta: &AssetMeta) -> Vec<u8> {
    let mut w = W(Vec::new());
    w.0.extend_from_slice(b"GMET");
    w.u8(1);
    w.u32(meta.frames);
    w.u32(meta.fps);
    if let Some(p) = &meta.pivot {
        w.u32(2);
        for v in p {
            w.f32(*v);
        }
    } else {
        w.u32(0);
    }
    if let Some(h) = &meta.hitbox {
        w.u32(4);
        for v in h {
            w.f32(*v);
        }
    } else {
        w.u32(0);
    }
    w.u32(meta.tags.len() as u32);
    for tag in &meta.tags {
        w.str(tag);
    }
    w.u32(meta.animations.len() as u32);
    for a in &meta.animations {
        w.str(&a.name);
        w.u32(a.from);
        w.u32(a.to);
        w.u32(a.fps);
        w.u8(mode_u8(a.mode));
    }
    w.u32(meta.layers.len() as u32);
    for l in &meta.layers {
        w.str(&l.name);
        w.u8(u8::from(l.visible));
    }
    w.u32(meta.sockets.len() as u32);
    for s in &meta.sockets {
        w.str(&s.name);
        w.f32(s.x);
        w.f32(s.y);
    }
    w.u32(meta.slices.len() as u32);
    for s in &meta.slices {
        w.str(&s.name);
        w.u32(s.x);
        w.u32(s.y);
        w.u32(s.w);
        w.u32(s.h);
        for m in s.margin {
            w.u32(m);
        }
    }
    w.u32(meta.ramps.len() as u32);
    for r in &meta.ramps {
        w.str(&r.name);
        w.u32(r.colors.len() as u32);
        w.0.extend_from_slice(&r.colors);
    }
    w.u32(meta.timeline.len() as u32);
    for t in &meta.timeline {
        w.str(&t.name);
        w.u32(t.from);
        w.u32(t.to);
        w.u8(mode_u8(t.mode));
    }
    w.u32(meta.frame_durations.len() as u32);
    for d in &meta.frame_durations {
        w.u32(*d);
    }
    if let Some(ts) = &meta.tileset {
        w.u8(1);
        w.u32(ts.tile_width);
        w.u32(ts.tile_height);
        w.u32(ts.margin_x);
        w.u32(ts.margin_y);
        w.u32(ts.spacing);
        w.u32(ts.first_index);
    } else {
        w.u8(0);
    }
    push_opt_u32(&mut w, meta.frame_width);
    push_opt_u32(&mut w, meta.frame_height);
    w.opt_str(&meta.image_hash);
    w.0
}

fn push_opt_u32(w: &mut W, value: Option<u32>) {
    match value {
        Some(v) => {
            w.u8(1);
            w.u32(v);
        }
        None => w.u8(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::{Animation, Socket, TilesetMeta};

    #[test]
    fn meta_roundtrips_binary() {
        let mut meta = AssetMeta {
            frames: 3,
            fps: 12,
            pivot: Some([1.5, 2.5]),
            hitbox: Some([0.0, 1.0, 8.0, 9.0]),
            tags: vec!["player".into()],
            ..AssetMeta::default()
        };
        meta.animations.push(Animation {
            name: "walk".into(),
            from: 0,
            to: 2,
            fps: 10,
            mode: LoopMode::PingPong,
        });
        meta.sockets.push(Socket {
            name: "hand".into(),
            x: 3.0,
            y: 4.0,
        });
        meta.tileset = Some(TilesetMeta {
            tile_width: 8,
            tile_height: 8,
            margin_x: 0,
            margin_y: 0,
            spacing: 0,
            first_index: 0,
        });
        meta.frame_width = Some(8);
        meta.frame_height = Some(8);
        meta.image_hash = Some("abc".into());
        let bytes = encode(&meta);
        assert_eq!(decode(&bytes).unwrap(), meta);
        let mut broken = bytes.clone();
        broken.pop();
        assert_eq!(decode(&broken).unwrap_err().code, "E178");
    }
}
