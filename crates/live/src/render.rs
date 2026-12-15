//! Headless Live View HUD summary (640x360 / compact 320x180): minimalist
//! warm-paper editorial layout rendered outside the game framebuffer (R9).
//! Uses only LIVE_PALETTE indices and deterministic layout.
use crate::LiveView;
use crate::render_aside::{draw_right, draw_timeline};
use crate::render_draw::{pill, rect, right_text, role_glyph, short, text, text_w};
use crate::render_panels::{draw_center, draw_left};
use crate::theme::live_palette;

const BORDER: u8 = 4;
const FAINT: u8 = 7;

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
    // Header band.
    rect(pixels, w, h, 0, 0, w, 36, theme.surface);
    rect(pixels, w, h, 0, 36, w, 1, BORDER);
    text(pixels, w, h, 12, 8, "GENFLUST", theme.text);
    text(
        pixels,
        w,
        h,
        12,
        21,
        "LIVE VIEW / HEADLESS SUMMARY",
        theme.muted,
    );
    let status = if view.calm() { "CALM" } else { "LIVE" };
    let status_w = text_w(status, 1) + 8;
    let status_x = w - 12 - status_w;
    pill(
        pixels,
        w,
        h,
        status_x,
        9,
        status,
        theme.surface,
        if view.calm() { theme.muted } else { theme.text },
        BORDER,
    );
    let task = if view.context.task.is_empty() {
        "NO TASK".to_string()
    } else {
        format!("TASK: {}", short(&view.context.task, 22))
    };
    let task_x = right_text(
        pixels,
        w,
        h,
        status_x.saturating_sub(12),
        9,
        &task,
        theme.muted,
        1,
    );
    let status_line = format!(
        "THEME {} | TICK {} | FX {}",
        theme.name.to_uppercase(),
        view.context.tick,
        view.effects().len()
    );
    let sy = right_text(pixels, w, h, w - 12, 22, &status_line, FAINT, 1);
    if !view.theme_warnings.is_empty() {
        right_text(
            pixels,
            w,
            h,
            sy.saturating_sub(10),
            22,
            &format!("{} WARN", view.theme_warnings.len()),
            theme.change,
            1,
        );
    }
    let _ = task_x;

    draw_left(view, pixels, w, h, theme);
    draw_center(view, pixels, w, h, theme);
    draw_right(view, pixels, w, h, theme);
    draw_timeline(view, pixels, w, h, theme);
    text(
        pixels,
        w,
        h,
        12,
        352,
        "ENGINE LIVE --OUT OUT/LIVE.PNG | --WINDOW INTERACTIVE | --CALM",
        FAINT,
    );
}

fn draw_compact(view: &LiveView, pixels: &mut [u8], w: usize, h: usize) {
    let theme = view.theme();
    let m = &view.metrics;
    rect(pixels, w, h, 0, 0, w, 18, theme.surface);
    rect(pixels, w, h, 0, 18, w, 1, BORDER);
    text(pixels, w, h, 6, 6, "GENFLUST / LIVE", theme.text);
    right_text(
        pixels,
        w,
        h,
        w.saturating_sub(6),
        6,
        if view.calm() { "CALM" } else { "LIVE" },
        theme.muted,
        1,
    );
    let y0 = 28usize;
    text(
        pixels,
        w,
        h,
        6,
        y0,
        &format!(
            "CHECKS {}X | TESTS {} OK {} FAIL | ERR {}",
            m.check_streak, m.tests_passed, m.tests_failed, m.errors
        ),
        if m.errors > 0 {
            theme.error
        } else {
            theme.text
        },
    );
    text(
        pixels,
        w,
        h,
        6,
        y0 + 12,
        &format!(
            "TASKS {} | CYCLES/MIN {} | TICK {}",
            m.task_done,
            m.cycles_per_minute(),
            view.context.tick
        ),
        theme.muted,
    );
    let mut fy = y0 + 30;
    for item in view.feed().iter().rev().take(5) {
        if fy + 10 > h.saturating_sub(20) {
            break;
        }
        rect(pixels, w, h, 6, fy + 1, 2, 8, item.color);
        let line = format!(
            "{} {} [{}]",
            role_glyph(item.role),
            short(&item.label, 28),
            item.category
        );
        text(pixels, w, h, 12, fy, &line, theme.text);
        fy += 11;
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
