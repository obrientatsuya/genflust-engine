//! Headless Live View HUD: a neon, stream-ready real-time dashboard rendered
//! outside the game framebuffer (R9). Inspired by Linear/Zed surfaces, Ops
//! dashboard hierarchy and gaming broadcast overlays; uses only the 32-colour
//! LIVE_PALETTE and deterministic layout so snapshots/tests are reproducible.
use crate::LiveView;
use crate::render_aside::{draw_right, draw_timeline};
use crate::render_draw::{
    card, pill, rect, right_text, role_glyph, short, text, text_scaled, text_w,
};
use crate::render_panels::{draw_center, draw_left};
use crate::theme::live_palette;

const BORDER: u8 = 4;
const FAINT: u8 = 7;
const PINK: u8 = 14;
const VIOLET: u8 = 28;
const CYAN: u8 = 12;
const LIME: u8 = 10;
const GOLD: u8 = 27;

pub fn render_dashboard(view: &LiveView, width: usize, height: usize) -> Vec<u8> {
    let w = width.max(1);
    let h = height.max(1);
    let theme = view.theme();
    let mut pixels = vec![theme.bg; w * h];
    if w == 640 && h == 360 {
        draw_hud(view, &mut pixels, w, h);
    } else {
        draw_compact(view, &mut pixels, w, h);
    }
    pixels
}

fn draw_hud(view: &LiveView, pixels: &mut [u8], w: usize, h: usize) {
    let theme = view.theme();
    // Broadcast gradient-style top rail.
    let rail = [PINK, VIOLET, CYAN, LIME, GOLD];
    let seg = w / rail.len();
    for (i, color) in rail.iter().enumerate() {
        rect(pixels, w, h, i * seg, 0, seg + 1, 2, *color);
    }
    // Header band.
    rect(pixels, w, h, 0, 2, w, 39, theme.surface);
    rect(pixels, w, h, 0, 41, w, 1, BORDER);
    card(pixels, w, h, 12, 11, 18, 18, VIOLET, PINK, theme.surface);
    text(pixels, w, h, 18, 17, "G", 15);
    text_scaled(pixels, w, h, 38, 8, "GENFLUST", theme.text, 2);
    text(pixels, w, h, 38, 25, "LIVE OPERATIONS HUD", theme.accent);

    let live_label = if view.calm() { "● CALM" } else { "● LIVE" };
    let live_w = text_w(live_label, 1) + 6;
    let live_x = w - 12 - live_w;
    pill(pixels, w, h, live_x, 7, live_label, PINK, 0, theme.surface);
    let task = if view.context.task.is_empty() {
        "TASK: NONE".to_string()
    } else {
        format!("TASK: {}", short(&view.context.task, 16))
    };
    right_text(
        pixels,
        w,
        h,
        live_x.saturating_sub(8),
        9,
        &task,
        theme.muted,
        1,
    );
    let status = format!(
        "TICK {} · THEME {} · CALM {} · SOUND {} · FX {}",
        view.context.tick,
        theme.name.to_uppercase(),
        if view.calm() { "ON" } else { "OFF" },
        if view.sound.enabled { "ON" } else { "OFF" },
        view.effects().len()
    );
    let status_x = right_text(pixels, w, h, w - 12, 25, &status, FAINT, 1);
    if !view.theme_warnings.is_empty() {
        right_text(
            pixels,
            w,
            h,
            status_x.saturating_sub(8),
            25,
            &format!("{} WARN", view.theme_warnings.len()),
            theme.change,
            1,
        );
    }

    draw_left(view, pixels, w, h, theme);
    draw_center(view, pixels, w, h, theme);
    draw_right(view, pixels, w, h, theme);
    draw_timeline(view, pixels, w, h, theme);
    text(
        pixels,
        w,
        h,
        12,
        351,
        "ENGINE LIVE --SOUND --OUT OUT/LIVE.PNG · THEME STREAM · CALM FOR REDUCED MOTION",
        FAINT,
    );
}

fn draw_compact(view: &LiveView, pixels: &mut [u8], w: usize, h: usize) {
    let theme = view.theme();
    let m = &view.metrics;
    rect(pixels, w, h, 0, 0, w, 2, PINK);
    rect(pixels, w, h, 0, 2, w, 18, theme.surface);
    text(pixels, w, h, 6, 7, "GENFLUST / LIVE HUD", theme.text);
    right_text(
        pixels,
        w,
        h,
        w.saturating_sub(6),
        7,
        if view.calm() { "● CALM" } else { "● LIVE" },
        PINK,
        1,
    );
    let y0 = h / 4;
    text(
        pixels,
        w,
        h,
        6,
        y0,
        &format!(
            "FOCUS: {}X CHECKS · {} TESTS OK · {} ERR",
            m.check_streak, m.tests_passed, m.errors
        ),
        if m.errors > 0 { theme.error } else { theme.ok },
    );
    text(
        pixels,
        w,
        h,
        6,
        y0 + 11,
        &format!(
            "CYCLES/MIN {} · TASKS {} · TICK {}",
            m.cycles_per_minute(),
            m.task_done,
            view.context.tick
        ),
        theme.muted,
    );
    let mut fy = y0 + 26;
    for item in view.feed().iter().rev().take(4) {
        if fy + 9 > h.saturating_sub(18) {
            break;
        }
        rect(pixels, w, h, 6, fy, 2, 8, item.color);
        let line = format!(
            "{} {} [{}]",
            role_glyph(item.role),
            short(&item.label, 26),
            item.category
        );
        text(pixels, w, h, 12, fy + 1, &line, theme.text);
        fy += 10;
    }
    let by = h.saturating_sub(14);
    rect(pixels, w, h, 6, by, w.saturating_sub(12), 1, BORDER);
    let events: Vec<_> = view.timeline.events().collect();
    let n = events.len();
    let slot = (w.saturating_sub(16) / n.max(1)).max(2);
    for (i, event) in events.iter().enumerate() {
        let bh = 3 + (event.sequence as usize % 7);
        let bx = 8 + i * slot;
        rect(
            pixels,
            w,
            h,
            bx,
            by.saturating_sub(bh),
            slot.saturating_sub(1).max(1),
            bh,
            event.color,
        );
    }
}

pub fn save_dashboard(
    view: &LiveView,
    width: usize,
    height: usize,
    out: &std::path::Path,
) -> Result<(), api::EngineError> {
    let pixels = render_dashboard(view, width, height);
    gfx::write_indexed_png(width, height, &pixels, &live_palette(), out)
}
