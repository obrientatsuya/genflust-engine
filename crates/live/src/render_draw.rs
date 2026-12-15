//! Primitivas de desenho do dashboard Live View (retângulo/texto bitmap,
//! cor por role, truncamento) separadas de render.rs para manter R1.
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

pub(crate) fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('~');
        out
    }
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

pub(crate) fn text(pixels: &mut [u8], w: usize, h: usize, x: usize, y: usize, s: &str, c: u8) {
    for (i, ch) in s.chars().enumerate() {
        let gx = x + i * 6;
        if gx + 5 >= w || y + 7 >= h {
            break;
        }
        for (row, bits) in glyph(ch).iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    put(pixels, w, h, gx + col, y + row, c);
                }
            }
        }
    }
}
