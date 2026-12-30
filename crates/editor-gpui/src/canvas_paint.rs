//! Direct canvas painting: visible pixel-run quads, grid overlay and logical
//! bounds, offset by canvas element's window origin.
use gpui::{Bounds, Window, fill, point, px, rgb, size};

use super::design::{BORDER, SURFACE, TEXT, TEXT_FAINT, TEXT_MUTED};

const CANVAS_BG: u32 = SURFACE;
const GRID_COLOR: u32 = BORDER;
const LIMIT_COLOR: u32 = TEXT;

pub(super) struct Frame<'a> {
    pub width: u32,
    pub height: u32,
    pub pixels: &'a [u8],
    pub colors: &'a [u32],
    pub zoom: u32,
    pub pan_x: f64,
    pub pan_y: f64,
    pub grid: bool,
    pub visible: Option<(u32, u32, u32, u32)>,
    pub viewport_w: u32,
    pub viewport_h: u32,
    /// Onion-skin neighbors: (offset, composite pixels).
    pub onion: &'a [(i32, Vec<u8>)],
}

#[derive(Clone, Copy)]
pub(super) struct Rect {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) w: f64,
    pub(super) h: f64,
}

pub(super) fn paint(window: &mut Window, bounds: Bounds<gpui::Pixels>, frame: &Frame<'_>) {
    let origin = (
        f64::from(f32::from(bounds.origin.x)),
        f64::from(f32::from(bounds.origin.y)),
    );
    let vw = f64::from(frame.viewport_w);
    let vh = f64::from(frame.viewport_h);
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
        CANVAS_BG,
    );
    let Some((x0, y0, x1, y1)) = frame.visible else {
        return;
    };
    let z = f64::from(frame.zoom);
    for y in y0..y1 {
        let mut x = x0;
        while x < x1 {
            let index = pixel(frame.pixels, frame.width, x, y);
            let mut end = x + 1;
            while end < x1 && pixel(frame.pixels, frame.width, end, y) == index {
                end += 1;
            }
            let color = frame.colors.get(index).copied().unwrap_or(CANVAS_BG);
            let rect = Rect {
                x: frame.pan_x + f64::from(x) * z,
                y: frame.pan_y + f64::from(y) * z,
                w: f64::from(end - x) * z,
                h: z,
            };
            paint_rect(window, origin, vp, rect, color);
            x = end;
        }
    }
    if !frame.onion.is_empty() {
        for (offset, pixels) in frame.onion {
            let tint = if *offset < 0 { TEXT_FAINT } else { TEXT_MUTED };
            for y in y0..y1 {
                let mut x = x0;
                while x < x1 {
                    let idx = pixel(pixels, frame.width, x, y);
                    let base_idx = pixel(frame.pixels, frame.width, x, y);
                    let mut end = x + 1;
                    while end < x1
                        && pixel(pixels, frame.width, end, y) == idx
                        && pixel(frame.pixels, frame.width, end, y) == base_idx
                    {
                        end += 1;
                    }
                    if idx != api::TRANSPARENT as usize && base_idx == api::TRANSPARENT as usize {
                        let rect = Rect {
                            x: frame.pan_x + f64::from(x) * z,
                            y: frame.pan_y + f64::from(y) * z,
                            w: f64::from(end - x) * z,
                            h: z,
                        };
                        paint_rect(window, origin, vp, rect, tint);
                    }
                    x = end;
                }
            }
        }
    }
    if frame.grid && frame.zoom >= 4 {
        for x in x0..=x1 {
            let lx = frame.pan_x + f64::from(x) * z;
            let rect = Rect {
                x: lx,
                y: 0.0,
                w: 1.0,
                h: vh,
            };
            paint_rect(window, origin, vp, rect, GRID_COLOR);
        }
        for y in y0..=y1 {
            let ly = frame.pan_y + f64::from(y) * z;
            let rect = Rect {
                x: 0.0,
                y: ly,
                w: vw,
                h: 1.0,
            };
            paint_rect(window, origin, vp, rect, GRID_COLOR);
        }
    }
    let w = f64::from(frame.width) * z;
    let h = f64::from(frame.height) * z;
    let edges = [
        Rect {
            x: frame.pan_x,
            y: frame.pan_y,
            w: 1.0,
            h,
        },
        Rect {
            x: frame.pan_x + w - 1.0,
            y: frame.pan_y,
            w: 1.0,
            h,
        },
        Rect {
            x: frame.pan_x,
            y: frame.pan_y,
            w,
            h: 1.0,
        },
        Rect {
            x: frame.pan_x,
            y: frame.pan_y + h - 1.0,
            w,
            h: 1.0,
        },
    ];
    for rect in edges {
        paint_rect(window, origin, vp, rect, LIMIT_COLOR);
    }
}

pub(super) fn pixel(pixels: &[u8], width: u32, x: u32, y: u32) -> usize {
    pixels.get((y * width + x) as usize).copied().unwrap_or(0) as usize
}

pub(super) fn paint_rect(
    window: &mut Window,
    origin: (f64, f64),
    viewport: (f64, f64),
    rect: Rect,
    color: u32,
) {
    let x0 = rect.x.max(0.0);
    let y0 = rect.y.max(0.0);
    let x1 = (rect.x + rect.w).min(viewport.0);
    let y1 = (rect.y + rect.h).min(viewport.1);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let bounds = Bounds::new(
        point(px((origin.0 + x0) as f32), px((origin.1 + y0) as f32)),
        size(px((x1 - x0) as f32), px((y1 - y0) as f32)),
    );
    window.paint_quad(fill(bounds, rgb(color)));
}
