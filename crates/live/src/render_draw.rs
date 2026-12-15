//! Drawing primitives for the Live View HUD dashboard: cards, scaled bitmap
//! text, semantic colours and deterministic layout helpers.
use crate::LiveView;
use crate::dashboard_font::glyph;

pub(crate) fn role_color(view: &LiveView, role: &str) -> u8 {
    match role {
        "ok" => view.theme().ok,
        "error" => view.theme().error,
        "change" => view.theme().change,
        "new" => view.theme().new,
        _ => view.theme().text,
    }
}

pub(crate) fn role_glyph(role: &str) -> char {
    match role {
        "ok" => '✓',
        "error" => '!',
        "change" => '◆',
        "new" => '+',
        _ => '·',
    }
}

pub(crate) fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else if max <= 1 {
        "~".into()
    } else {
        let mut out: String = s.chars().take(max - 1).collect();
        out.push('~');
        out
    }
}

pub(crate) fn text_w(s: &str, scale: usize) -> usize {
    s.chars().count() * 6 * scale.max(1)
}

fn put(pixels: &mut [u8], w: usize, h: usize, x: usize, y: usize, c: u8) {
    if x < w && y < h {
        pixels[y * w + x] = c;
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn rect(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    x: usize,
    y: usize,
    rw: usize,
    rh: usize,
    c: u8,
) {
    for py in y..(y + rh).min(h) {
        for px in x..(x + rw).min(w) {
            put(pixels, w, h, px, py, c);
        }
    }
}

/// Filled card with a 1px border and softly cut 1px corners.
#[allow(clippy::too_many_arguments)]
pub(crate) fn card(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    x: usize,
    y: usize,
    cw: usize,
    ch: usize,
    fill: u8,
    border: u8,
    outer: u8,
) {
    if cw < 3 || ch < 3 || x >= w || y >= h {
        return;
    }
    rect(pixels, w, h, x + 1, y, cw.saturating_sub(2), ch, fill);
    rect(pixels, w, h, x, y + 1, cw, ch.saturating_sub(2), fill);
    rect(pixels, w, h, x + 1, y, cw.saturating_sub(2), 1, border);
    rect(
        pixels,
        w,
        h,
        x + 1,
        y + ch - 1,
        cw.saturating_sub(2),
        1,
        border,
    );
    rect(pixels, w, h, x, y + 1, 1, ch.saturating_sub(2), border);
    rect(
        pixels,
        w,
        h,
        x + cw - 1,
        y + 1,
        1,
        ch.saturating_sub(2),
        border,
    );
    for (cx, cy) in [
        (x, y),
        (x + cw - 1, y),
        (x, y + ch - 1),
        (x + cw - 1, y + ch - 1),
    ] {
        put(pixels, w, h, cx, cy, outer);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pill(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    x: usize,
    y: usize,
    label: &str,
    bg: u8,
    fg: u8,
    outer: u8,
) -> usize {
    let pw = text_w(label, 1) + 6;
    card(pixels, w, h, x, y, pw, 13, bg, bg, outer);
    text(pixels, w, h, x + 3, y + 3, label, fg);
    pw
}

pub(crate) fn text(pixels: &mut [u8], w: usize, h: usize, x: usize, y: usize, s: &str, c: u8) {
    text_scaled(pixels, w, h, x, y, s, c, 1);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn text_scaled(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    x: usize,
    y: usize,
    s: &str,
    c: u8,
    scale: usize,
) -> usize {
    let scale = scale.max(1);
    let cell_w = 6 * scale;
    let cell_h = 7 * scale;
    let mut count = 0;
    for (i, ch) in s.chars().enumerate() {
        let gx = x + i * cell_w;
        if gx + 5 * scale >= w || y + cell_h > h {
            break;
        }
        for (row, bits) in glyph(ch).iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    rect(
                        pixels,
                        w,
                        h,
                        gx + col * scale,
                        y + row * scale,
                        scale,
                        scale,
                        c,
                    );
                }
            }
        }
        count += 1;
    }
    count
}

/// Draw scaled text truncated to fit `max_w` pixels; returns start x.
#[allow(clippy::too_many_arguments)]
pub(crate) fn fit_text(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    x: usize,
    y: usize,
    s: &str,
    c: u8,
    scale: usize,
    max_w: usize,
) {
    let max_chars = (max_w / (6 * scale.max(1))).max(1);
    text_scaled(pixels, w, h, x, y, &short(s, max_chars), c, scale);
}

/// Draw text aligned to a right edge; returns the start x.
#[allow(clippy::too_many_arguments)]
pub(crate) fn right_text(
    pixels: &mut [u8],
    w: usize,
    h: usize,
    right: usize,
    y: usize,
    s: &str,
    c: u8,
    scale: usize,
) -> usize {
    let width = text_w(s, scale);
    let x = right.saturating_sub(width);
    text_scaled(pixels, w, h, x, y, s, c, scale);
    x
}
