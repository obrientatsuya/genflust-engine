//! Raster: executa comandos de desenho sobre o framebuffer (docs/visao.md
//! §3.2: command buffer → raster → framebuffer). Clipping antes de rasterizar;
//! sprites opacos copiam linhas inteiras sem branch por pixel (ENG-06-17).
use api::Command;

use crate::{Framebuffer, IndexedSprite};

pub struct Raster {
    cam_x: i32,
    cam_y: i32,
    /// 0 = unknown, 1 = opaque row-copy fast path, 2 = has transparency.
    opaque_cache: Vec<u8>,
}

impl Default for Raster {
    fn default() -> Self {
        Self::new()
    }
}

impl Raster {
    pub fn new() -> Self {
        Self {
            cam_x: 0,
            cam_y: 0,
            opaque_cache: Vec::new(),
        }
    }

    /// Executes a batch of commands in emission order (stable, R7).
    pub fn exec(&mut self, commands: &[Command], sprites: &[IndexedSprite], fb: &mut Framebuffer) {
        for cmd in commands {
            match cmd {
                Command::Clear { color } => fb.clear(*color),
                Command::Cam { x, y } => {
                    self.cam_x = *x;
                    self.cam_y = *y;
                }
                Command::Rect { x, y, w, h, color } => {
                    fb.fill_rect(
                        x.saturating_sub(self.cam_x),
                        y.saturating_sub(self.cam_y),
                        *w,
                        *h,
                        *color,
                    );
                }
                Command::RectB { x, y, w, h, color } => {
                    self.rectb(
                        fb,
                        x.saturating_sub(self.cam_x),
                        y.saturating_sub(self.cam_y),
                        *w,
                        *h,
                        *color,
                    );
                }
                Command::Spr {
                    index,
                    x,
                    y,
                    flipx,
                    flipy,
                    label,
                } => {
                    if let Some(sprite) = sprites.get(*index as usize) {
                        let opaque = self.is_opaque(*index as usize, sprite);
                        let dx = x.saturating_sub(self.cam_x);
                        let dy = y.saturating_sub(self.cam_y);
                        self.spr(fb, sprite, dx, dy, *flipx, *flipy, opaque);
                        if let Some(name) = label {
                            crate::draw_text(
                                fb,
                                name,
                                dx.saturating_add(2),
                                dy.saturating_add(2),
                                1,
                            );
                        }
                    }
                }
                Command::Text { s, x, y, color } => {
                    crate::draw_text(
                        fb,
                        s,
                        x.saturating_sub(self.cam_x),
                        y.saturating_sub(self.cam_y),
                        *color,
                    );
                }
            }
        }
    }

    fn is_opaque(&mut self, index: usize, sprite: &IndexedSprite) -> bool {
        if self.opaque_cache.len() <= index {
            self.opaque_cache.resize(index + 1, 0);
        }
        let slot = &mut self.opaque_cache[index];
        if *slot == 0 {
            *slot = if sprite.pixels.iter().all(|p| *p != api::TRANSPARENT) {
                1
            } else {
                2
            };
        }
        *slot == 1
    }

    fn rectb(&self, fb: &mut Framebuffer, x: i32, y: i32, w: i32, h: i32, color: u8) {
        if w <= 0 || h <= 0 {
            return;
        }
        fb.fill_rect(x, y, w, 1, color);
        fb.fill_rect(x, y.saturating_add(h - 1), w, 1, color);
        fb.fill_rect(x, y, 1, h, color);
        fb.fill_rect(x.saturating_add(w - 1), y, 1, h, color);
    }

    #[allow(clippy::too_many_arguments)]
    fn spr(
        &self,
        fb: &mut Framebuffer,
        s: &IndexedSprite,
        x: i32,
        y: i32,
        flipx: bool,
        flipy: bool,
        opaque: bool,
    ) {
        // Clip em i64: as coordenadas vem do Luau e podem ser i32::MIN/MAX;
        // aritmetica em i32 estouraria (panic em debug, wrap em release).
        let sw = i64::from(s.width);
        let sh = i64::from(s.height);
        let x = i64::from(x);
        let y = i64::from(y);
        let fw = fb.width as i64;
        let fh = fb.height as i64;
        if sw <= 0 || sh <= 0 || x >= fw || y >= fh || x + sw <= 0 || y + sh <= 0 {
            return;
        }
        let px0 = (-x).max(0);
        let py0 = (-y).max(0);
        let px1 = (fw - x).min(sw);
        let py1 = (fh - y).min(sh);
        if px0 >= px1 || py0 >= py1 {
            return;
        }
        let fb_w = fb.width;
        for py in py0..py1 {
            let sy = if flipy { sh - 1 - py } else { py } as usize;
            let src_row = sy * s.width as usize;
            let dst_row = (y + py) as usize * fb_w;
            if !flipx && opaque {
                let src = &s.pixels[src_row + px0 as usize..src_row + px1 as usize];
                let dst =
                    &mut fb.pixels[dst_row + (x + px0) as usize..dst_row + (x + px1) as usize];
                dst.copy_from_slice(src);
                continue;
            }
            for px in px0..px1 {
                let sx = if flipx { sw - 1 - px } else { px } as usize;
                let color = s.pixels[src_row + sx];
                if color != api::TRANSPARENT {
                    fb.pixels[dst_row + (x + px) as usize] = color;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IndexedSprite;

    fn dot() -> IndexedSprite {
        IndexedSprite {
            width: 2,
            height: 2,
            pixels: vec![1, 1, 1, 1],
        }
    }

    #[test]
    fn extreme_coordinates_do_not_overflow_i32() {
        let mut fb = Framebuffer::new();
        let sprites = vec![dot()];
        let mut r = Raster::new();
        let cmds = vec![
            Command::Cam { x: -1, y: 0 },
            Command::Spr {
                index: 0,
                x: i32::MAX,
                y: 0,
                flipx: false,
                flipy: false,
                label: None,
            },
            Command::Cam { x: 0, y: 0 },
            Command::Spr {
                index: 0,
                x: i32::MIN,
                y: i32::MIN,
                flipx: true,
                flipy: true,
                label: None,
            },
            Command::Spr {
                index: 0,
                x: i32::MIN,
                y: 3,
                flipx: false,
                flipy: false,
                label: Some("lbl".into()),
            },
            Command::Rect {
                x: i32::MAX,
                y: 0,
                w: 2,
                h: 2,
                color: 3,
            },
            Command::RectB {
                x: i32::MIN,
                y: i32::MIN,
                w: 2,
                h: 2,
                color: 3,
            },
            Command::Text {
                s: "AB".into(),
                x: i32::MAX,
                y: 0,
                color: 3,
            },
        ];
        r.exec(&cmds, &sprites, &mut fb);
        // Nada desses comandos extremos pode pintar dentro do framebuffer.
        assert!(fb.pixels().iter().all(|&p| p == 0));
    }
}
