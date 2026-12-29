//! Preview and fit-to-bounds painting (unit-scale preview, thumbnails, animation preview).
use gpui::{Bounds, Window};

use super::canvas_paint::{Rect, paint_rect, pixel};
/// Paint a unit-scale indexed preview with one quad per horizontal colour run.
pub(super) fn paint_preview(
    window: &mut Window,
    bounds: Bounds<gpui::Pixels>,
    width: u32,
    height: u32,
    pixels: &[u8],
    colors: &[u32],
    background: u32,
) {
    let origin = (
        f64::from(f32::from(bounds.origin.x)),
        f64::from(f32::from(bounds.origin.y)),
    );
    let vw = f64::from(width.max(1));
    let vh = f64::from(height.max(1));
    let vp = (vw, vh);
    paint_rect(
        window,
        origin,
        vp,
        Rect {
            x: 0.0,
            y: 0.0,
            w: vw,
            h: vh,
        },
        background,
    );
    for y in 0..height {
        let mut x = 0;
        while x < width {
            let index = pixel(pixels, width, x, y);
            let mut end = x + 1;
            while end < width && pixel(pixels, width, end, y) == index {
                end += 1;
            }
            let color = colors.get(index).copied().unwrap_or(background);
            let rect = Rect {
                x: f64::from(x),
                y: f64::from(y),
                w: f64::from(end - x),
                h: 1.0,
            };
            paint_rect(window, origin, vp, rect, color);
            x = end;
        }
    }
}

/// Paint a sprite scaled to fit the element bounds (thumbnails, animation
/// preview). Pixel-art nearest neighbour; integer upscale when possible.
pub(super) fn paint_fit(
    window: &mut Window,
    bounds: Bounds<gpui::Pixels>,
    width: u32,
    height: u32,
    pixels: &[u8],
    colors: &[u32],
    background: u32,
) {
    let origin = (
        f64::from(f32::from(bounds.origin.x)),
        f64::from(f32::from(bounds.origin.y)),
    );
    let bw = f64::from(f32::from(bounds.size.width)).max(1.0);
    let bh = f64::from(f32::from(bounds.size.height)).max(1.0);
    let vp = (bw, bh);
    paint_rect(
        window,
        origin,
        vp,
        Rect {
            x: 0.0,
            y: 0.0,
            w: bw,
            h: bh,
        },
        background,
    );
    let sw = width.max(1) as usize;
    let sh = height.max(1) as usize;
    if pixels.len() < sw * sh {
        return;
    }
    let avail_w = (bw - 4.0).max(1.0);
    let avail_h = (bh - 4.0).max(1.0);
    let src_w = sw as f64;
    let src_h = sh as f64;
    if src_w <= avail_w && src_h <= avail_h {
        let scale = (avail_w / src_w).min(avail_h / src_h).floor().max(1.0);
        let dw = src_w * scale;
        let dh = src_h * scale;
        let ox = ((bw - dw) / 2.0).floor();
        let oy = ((bh - dh) / 2.0).floor();
        for y in 0..sh {
            let mut x = 0usize;
            while x < sw {
                let idx = pixel(pixels, width, x as u32, y as u32);
                let mut end = x + 1;
                while end < sw && pixel(pixels, width, end as u32, y as u32) == idx {
                    end += 1;
                }
                let color = colors.get(idx).copied().unwrap_or(background);
                let rect = Rect {
                    x: ox + x as f64 * scale,
                    y: oy + y as f64 * scale,
                    w: (end - x) as f64 * scale,
                    h: scale,
                };
                paint_rect(window, origin, vp, rect, color);
                x = end;
            }
        }
        return;
    }
    // Downscale nearest-neighbour: sample destination cells and merge runs.
    let ratio = (avail_w / src_w).min(avail_h / src_h);
    let dw = (src_w * ratio).floor().max(1.0);
    let dh = (src_h * ratio).floor().max(1.0);
    let ox = ((bw - dw) / 2.0).floor();
    let oy = ((bh - dh) / 2.0).floor();
    for dy in 0..dh as usize {
        let sy = (dy as f64 * src_h / dh).floor() as u32;
        let mut dx = 0usize;
        while dx < dw as usize {
            let sx = (dx as f64 * src_w / dw).floor() as u32;
            let idx = pixel(pixels, width, sx, sy);
            let mut end = dx + 1;
            while end < dw as usize {
                let esx = (end as f64 * src_w / dw).floor() as u32;
                if pixel(pixels, width, esx, sy) != idx {
                    break;
                }
                end += 1;
            }
            let color = colors.get(idx).copied().unwrap_or(background);
            let rect = Rect {
                x: ox + dx as f64,
                y: oy + dy as f64,
                w: (end - dx) as f64,
                h: 1.0,
            };
            paint_rect(window, origin, vp, rect, color);
            dx = end;
        }
    }
}
