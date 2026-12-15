//! Live View HUD sections: focus/KPI rail, event stream, live panels,
//! momentum pulses and the bottom timeline. Coordinates are designed for the
//! 640x360 stream canvas and use the curated LIVE_PALETTE indices.
use crate::LiveView;
use crate::render_draw::{
    card, fit_text, rect, right_text, role_glyph, short, text, text_scaled, text_w,
};
use crate::theme::Theme;

const ELEVATED: u8 = 3;
const BORDER: u8 = 4;
const FAINT: u8 = 7;
const PINK: u8 = 14;
const VIOLET: u8 = 28;
const LIME: u8 = 10;
const CYAN: u8 = 12;
const NAVY: u8 = 17;

pub(crate) fn surface(theme: &Theme) -> u8 {
    theme.surface
}

pub(crate) fn draw_left(view: &LiveView, px: &mut [u8], w: usize, h: usize, theme: &Theme) {
    let bg = theme.bg;
    let x = 12usize;
    let cw = 164usize;
    let m = &view.metrics;
    // Focus hero card.
    card(px, w, h, x, 48, cw, 92, surface(theme), BORDER, bg);
    rect(px, w, h, x + 1, 48, cw - 2, 2, LIME);
    text(px, w, h, x + 8, 57, "FOCUS NOW", theme.muted);
    let streak = format!("{}X", m.check_streak);
    let streak_color = if m.check_streak > 0 { theme.ok } else { FAINT };
    text_scaled(px, w, h, x + 8, 68, &streak, streak_color, 3);
    right_text(
        px,
        w,
        h,
        x + cw - 8,
        70,
        &format!("BEST {}X", m.best_check_streak),
        FAINT,
        1,
    );
    text(px, w, h, x + 8, 93, "CHECK STREAK", FAINT);
    let tests = format!("TESTS {} OK · {} FAIL", m.tests_passed, m.tests_failed);
    let tests_color = if m.tests_failed > 0 {
        theme.error
    } else {
        theme.muted
    };
    text(px, w, h, x + 8, 105, &short(&tests, 24), tests_color);
    // Momentum meter based on streak.
    rect(px, w, h, x + 8, 118, cw - 16, 5, ELEVATED);
    let ratio = (m.check_streak as f32 / 5.0).clamp(0.0, 1.0);
    let fill_w = ((cw - 16) as f32 * ratio).round() as usize;
    if fill_w > 0 {
        rect(px, w, h, x + 8, 118, fill_w, 5, theme.ok);
    }
    text(px, w, h, x + 8, 128, "FIVE CHECKS = HOT STREAK", FAINT);

    // KPI 2x2 grid.
    let kpis = [
        (
            "CYCLES/MIN",
            m.cycles_per_minute().to_string(),
            theme.new,
            "60S WINDOW".to_string(),
        ),
        (
            "TASKS DONE",
            m.task_done.to_string(),
            LIME,
            if m.rejected_tasks > 0 {
                format!("{} REJECTED", m.rejected_tasks)
            } else {
                "ON TRACK".into()
            },
        ),
        (
            "TESTS OK",
            m.tests_passed.to_string(),
            theme.ok,
            if m.tests_failed > 0 {
                format!("{} FAILED", m.tests_failed)
            } else {
                "ALL GREEN".into()
            },
        ),
        (
            "ERRORS",
            m.errors.to_string(),
            if m.errors > 0 { theme.error } else { FAINT },
            if m.errors > 0 {
                "NEEDS FIX".into()
            } else {
                "CLEAN".into()
            },
        ),
    ];
    for (i, (label, value, color, sub)) in kpis.iter().enumerate() {
        let kx = x + (i % 2) * 86;
        let ky = 148 + (i / 2) * 58;
        card(px, w, h, kx, ky, 78, 50, surface(theme), BORDER, bg);
        rect(px, w, h, kx + 1, ky, 76, 2, *color);
        text(px, w, h, kx + 7, ky + 7, label, FAINT);
        text_scaled(px, w, h, kx + 7, ky + 17, value, *color, 2);
        fit_text(px, w, h, kx + 7, ky + 37, sub, theme.muted, 1, 64);
    }

    // Current task strip.
    card(px, w, h, x, 264, cw, 20, NAVY, VIOLET, bg);
    text(px, w, h, x + 8, 271, "TASK", theme.accent);
    let task = if view.context.task.is_empty() {
        "NO TASK SET".to_string()
    } else {
        short(&view.context.task, 18)
    };
    fit_text(px, w, h, x + 40, 271, &task, theme.text, 1, 116);
}

pub(crate) fn draw_center(view: &LiveView, px: &mut [u8], w: usize, h: usize, theme: &Theme) {
    let bg = theme.bg;
    let x = 184usize;
    let cw = 272usize;
    let cy = 48usize;
    let ch = 206usize;
    card(px, w, h, x, cy, cw, ch, surface(theme), BORDER, bg);
    // Gradient-like top rail.
    let rail = [PINK, VIOLET, CYAN, LIME];
    let seg = (cw - 2) / rail.len();
    for (i, color) in rail.iter().enumerate() {
        rect(px, w, h, x + 1 + i * seg, cy, seg, 2, *color);
    }
    text(px, w, h, x + 10, cy + 9, "LIVE EVENT STREAM", theme.accent);
    right_text(
        px,
        w,
        h,
        x + cw - 10,
        cy + 9,
        &format!("{} EVENTS", view.processed_events()),
        FAINT,
        1,
    );
    rect(px, w, h, x + 1, cy + 22, cw - 2, 1, BORDER);

    let feed: Vec<_> = view.feed().iter().rev().take(8).collect();
    if feed.is_empty() {
        text_scaled(px, w, h, x + 68, cy + 86, "NO EVENTS YET", theme.muted, 2);
        text(
            px,
            w,
            h,
            x + 46,
            cy + 112,
            "RUN ENGINE CYCLE TO START THE STREAM",
            FAINT,
        );
        text(
            px,
            w,
            h,
            x + 92,
            cy + 130,
            "LIVE WILL LIGHT UP HERE",
            theme.accent,
        );
    } else {
        for (i, item) in feed.iter().enumerate() {
            let ry = cy + 28 + i * 21;
            if ry + 18 > cy + ch - 4 {
                break;
            }
            let fill = if i == 0 { ELEVATED } else { theme.bg };
            rect(px, w, h, x + 6, ry, cw - 12, 18, fill);
            rect(px, w, h, x + 6, ry, 3, 18, item.color);
            // Role glyph in a tiny colour chip.
            rect(px, w, h, x + 14, ry + 4, 12, 10, theme.bg);
            text(
                px,
                w,
                h,
                x + 17,
                ry + 6,
                &role_glyph(item.role).to_string(),
                item.color,
            );
            let meta = format!("{} T{}", item.category.to_uppercase(), item.tick);
            let meta_color = if i == 0 { item.color } else { FAINT };
            let meta_x = right_text(px, w, h, x + cw - 12, ry + 6, &meta, meta_color, 1);
            let label_max = meta_x.saturating_sub(x + 32).saturating_sub(6);
            fit_text(
                px,
                w,
                h,
                x + 32,
                ry + 6,
                &item.label,
                theme.text,
                1,
                label_max,
            );
        }
    }

    // Active FX ticker.
    let fy = 262usize;
    card(px, w, h, x, fy, cw, 22, NAVY, BORDER, bg);
    text(px, w, h, x + 8, fy + 8, "FX", theme.accent);
    if view.effects().is_empty() {
        text(
            px,
            w,
            h,
            x + 30,
            fy + 8,
            "FRAME CLEAN · NO ACTIVE EFFECT",
            FAINT,
        );
    } else {
        let mut ex = x + 30usize;
        let end = x + cw - 8;
        for effect in view.effects().iter().rev().take(3) {
            let label = format!(
                "{} {} {}MS",
                role_glyph(effect.role),
                effect.role.to_uppercase(),
                effect.remaining_ms
            );
            let ew = text_w(&label, 1);
            if ex + ew > end {
                break;
            }
            text(px, w, h, ex, fy + 8, &label, effect.color);
            ex += ew + 8;
        }
    }
}
