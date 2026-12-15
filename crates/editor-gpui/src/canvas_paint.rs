//! Direct canvas painting: visible pixel-run quads, grid overlay and logical
//! bounds, offset by canvas element's window origin.
use gpui::{Bounds, Window, fill, point, px, rgb, size};

const CANVAS_BG: u32 = 0xF1EFEA;
const GRID_COLOR: u32 = 0xE2DFD8;
const LIMIT_COLOR: u32 = 0x111111;

pub(super) struct Frame<'a> {
    pub width: u32,
    pub height: u32,
    pub pixels: &'a [u8],
    pub colors: &'a [u32; 32],
    pub zoom: u32,
    pub pan_x: f64,
    pub pan_y: f64,
    pub grid: bool,
    pub visible: Option<(u32, u32, u32, u32)>,
    pub viewport_w: u32,
    pub viewport_h: u32,
}

#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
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

/// Paint a 1x indexed preview with one quad per horizontal colour run.
pub(super) fn paint_preview(
    window: &mut Window,
    bounds: Bounds<gpui::Pixels>,
    width: u32,
    height: u32,
    pixels: &[u8],
    colors: &[u32; 32],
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

fn pixel(pixels: &[u8], width: u32, x: u32, y: u32) -> usize {
    pixels.get((y * width + x) as usize).copied().unwrap_or(0) as usize
}

fn paint_rect(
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
