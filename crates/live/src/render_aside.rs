//! Live View HUD right rail and bottom timeline sections.
use api::PanelContext;

use crate::LiveView;
use crate::render_draw::{
    card, fit_text, rect, right_text, role_color, short, text, text_scaled, text_w,
};
use crate::render_panels::surface;
use crate::theme::Theme;

const BORDER: u8 = 4;
const FAINT: u8 = 7;
const PINK: u8 = 14;
const VIOLET: u8 = 28;
const CYAN: u8 = 12;
const LIME: u8 = 10;

pub(crate) fn draw_right(view: &LiveView, px: &mut [u8], w: usize, h: usize, theme: &Theme) {
    let bg = theme.bg;
    let x = 464usize;
    let cw = 164usize;
    let m = &view.metrics;

    // Stream pulse card with animated-looking equalizer derived from events.
    card(px, w, h, x, 48, cw, 84, surface(theme), BORDER, bg);
    rect(px, w, h, x + 1, 48, cw - 2, 2, PINK);
    text(px, w, h, x + 8, 57, "STREAM PULSE", theme.muted);
    let processed = view.processed_events();
    text_scaled(px, w, h, x + 8, 68, &processed.to_string(), theme.new, 2);
    right_text(px, w, h, x + cw - 8, 73, "EVENTS OBSERVED", FAINT, 1);
    text(
        px,
        w,
        h,
        x + 8,
        88,
        &format!(
            "BEST STREAK {}X · TASKS {}",
            m.best_check_streak, m.task_done
        ),
        FAINT,
    );
    // Equalizer bars (deterministic from processed events + timeline sequence).
    let seed = processed.wrapping_mul(2654435761) ^ view.timeline.len() as u64;
    let bars = 14usize;
    for i in 0..bars {
        let base = ((seed >> (i % 16)) & 0xF) as usize;
        let bh = 4 + (base % 14);
        let color = match i % 4 {
            0 => PINK,
            1 => VIOLET,
            2 => CYAN,
            _ => LIME,
        };
        rect(px, w, h, x + 8 + i * 10, 122 - bh, 6, bh, color);
    }

    // Live panels (from registry, read-only).
    card(px, w, h, x, 140, cw, 74, surface(theme), BORDER, bg);
    text(px, w, h, x + 8, 148, "LIVE PANELS", theme.accent);
    let panels = view.registry.render_panels(&PanelContext {
        theme: theme.name.clone(),
        calm: view.calm(),
        tick: view.context.tick,
        task: view.context.task.clone(),
        revision: view.context.revision.clone(),
    });
    let mut py = 160usize;
    let mut shown = 0usize;
    for (panel_id, lines) in &panels {
        for line in lines.iter().rev().take(2) {
            if shown >= 4 || py + 10 > 210 {
                break;
            }
            let color = role_color(view, line.role);
            rect(px, w, h, x + 8, py + 2, 4, 4, color);
            let title = format!("{} · {}", panel_id, line.title);
            fit_text(px, w, h, x + 16, py, &title, theme.text, 1, cw - 26);
            py += 11;
            shown += 1;
        }
        if shown >= 4 {
            break;
        }
    }
    if shown == 0 {
        text(px, w, h, x + 8, 168, "NO PANEL ACTIVITY YET", FAINT);
        text(px, w, h, x + 8, 180, "NEXT: RUN ENGINE CYCLE", theme.accent);
    }

    // Signal mix + next action (RCD: data -> action).
    card(px, w, h, x, 222, cw, 62, surface(theme), BORDER, bg);
    text(px, w, h, x + 8, 230, "SIGNAL MIX", theme.muted);
    let mut counts = [0usize; 4];
    for event in view.timeline.events() {
        match event.role {
            "ok" => counts[0] += 1,
            "error" => counts[1] += 1,
            "change" => counts[2] += 1,
            "new" => counts[3] += 1,
            _ => {}
        }
    }
    let entries = [
        ("OK", counts[0], theme.ok),
        ("ERR", counts[1], theme.error),
        ("CHG", counts[2], theme.change),
        ("NEW", counts[3], theme.new),
    ];
    for (i, (label, count, color)) in entries.iter().enumerate() {
        let ex = x + 8 + (i % 2) * 78;
        let ey = 242 + (i / 2) * 12;
        rect(px, w, h, ex, ey + 2, 5, 5, *color);
        text(
            px,
            w,
            h,
            ex + 10,
            ey,
            &format!("{label} {count}"),
            theme.text,
        );
    }
    let next = if m.errors > 0 {
        format!("NEXT: FIX {} ERROR(S)", m.errors)
    } else if view.context.task.is_empty() {
        "NEXT: SET A TASK".to_string()
    } else if m.check_streak == 0 {
        "NEXT: RUN ENGINE CHECK".to_string()
    } else {
        "NEXT: KEEP STREAK ALIVE".to_string()
    };
    let next_color = if m.errors > 0 { theme.error } else { theme.ok };
    fit_text(px, w, h, x + 8, 270, &next, next_color, 1, cw - 16);
}

pub(crate) fn draw_timeline(view: &LiveView, px: &mut [u8], w: usize, h: usize, theme: &Theme) {
    let bg = theme.bg;
    let x = 12usize;
    let y = 292usize;
    let cw = 616usize;
    card(px, w, h, x, y, cw, 56, surface(theme), BORDER, bg);
    text(px, w, h, x + 10, y + 8, "TIMELINE", theme.accent);
    let checks = view
        .timeline
        .page(Some(crate::spec::Category::Check), 2, 1, 12);
    let all = view.timeline.page(None, 2, 1, 12);
    let meta = format!(
        "{} EVENTS · CHECK {} · TOTAL {} · DROPPED {}",
        view.timeline.len(),
        checks.total,
        all.total,
        view.timeline.dropped()
    );
    text(px, w, h, x + 68, y + 8, &short(&meta, 46), theme.muted);
    // Legend right aligned.
    let legend = [
        ("OK", theme.ok),
        ("ERR", theme.error),
        ("CHG", theme.change),
        ("NEW", theme.new),
    ];
    let mut lx = x + cw - 12;
    for (label, color) in legend.iter().rev() {
        let tw = text_w(label, 1);
        lx = lx.saturating_sub(tw);
        text(px, w, h, lx, y + 8, label, *color);
        lx = lx.saturating_sub(10);
        rect(px, w, h, lx, y + 10, 5, 5, *color);
        lx = lx.saturating_sub(8);
    }
    let base_y = y + 45;
    rect(px, w, h, x + 10, base_y, cw - 20, 1, BORDER);
    let events: Vec<_> = view.timeline.events().collect();
    if events.is_empty() {
        text(
            px,
            w,
            h,
            x + 184,
            y + 28,
            "NO TIMELINE EVENTS YET — RUN ENGINE CYCLE",
            FAINT,
        );
        return;
    }
    // Show up to 48 latest events distributed across the full track.
    let start = events.len().saturating_sub(48);
    let shown = &events[start..];
    let track_w = cw - 32;
    let n = shown.len();
    let slot = (track_w / n).max(3);
    let bar_w = slot.saturating_sub(2).clamp(2, 10);
    for (i, event) in shown.iter().enumerate() {
        let bh = 7 + (event.sequence as usize % 17) + if event.role == "error" { 4 } else { 0 };
        let bh = bh.min(20);
        let bx = x + 16 + i * slot + (slot - bar_w) / 2;
        rect(px, w, h, bx, base_y - bh, bar_w, bh, event.color);
        rect(px, w, h, bx, base_y - bh, bar_w, 1, theme.text);
    }
    // Tick markers under the baseline.
    for tick in 0..8 {
        let tx = x + 16 + tick * (track_w / 8);
        rect(px, w, h, tx, base_y + 2, 1, 3, FAINT);
    }
}
