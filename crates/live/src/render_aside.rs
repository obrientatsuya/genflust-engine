//! Headless HUD right rail (panels + next action) and bottom timeline.
use api::PanelContext;

use crate::LiveView;
use crate::render_draw::{card, fit_text, rect, right_text, role_color, short, text};
use crate::theme::Theme;

const BORDER: u8 = 4;
const FAINT: u8 = 7;

pub(crate) fn draw_right(view: &LiveView, px: &mut [u8], w: usize, h: usize, theme: &Theme) {
    let bg = theme.bg;
    let x = 452usize;
    let y = 46usize;
    let cw = 176usize;
    let ch = 248usize;
    let m = &view.metrics;
    card(px, w, h, x, y, cw, ch, theme.surface, BORDER, bg);
    text(px, w, h, x + 10, y + 10, "NOTES", theme.muted);
    right_text(
        px,
        w,
        h,
        x + cw - 10,
        y + 10,
        &format!("{} OBS", view.processed_events()),
        FAINT,
        1,
    );
    rect(px, w, h, x + 1, y + 22, cw - 2, 1, BORDER);
    let panels = view.registry.render_panels(&PanelContext {
        theme: theme.name.clone(),
        calm: view.calm(),
        tick: view.context.tick,
        task: view.context.task.clone(),
        revision: view.context.revision.clone(),
    });
    let mut py = y + 32usize;
    let mut shown = 0usize;
    for (panel_id, lines) in &panels {
        if panel_id == "activity" {
            continue;
        }
        for line in lines.iter().rev().take(2) {
            if shown >= 5 || py + 18 > y + 172 {
                break;
            }
            let color = role_color(view, line.role);
            rect(px, w, h, x + 10, py + 3, 2, 10, color);
            let title = format!("{panel_id} / {}", line.title);
            fit_text(
                px,
                w,
                h,
                x + 18,
                py,
                &short(&title, 24),
                theme.text,
                1,
                cw - 28,
            );
            fit_text(
                px,
                w,
                h,
                x + 18,
                py + 10,
                &short(&line.detail, 24),
                theme.muted,
                1,
                cw - 28,
            );
            py += 25;
            shown += 1;
        }
        if shown >= 5 {
            break;
        }
    }
    if shown == 0 {
        text(px, w, h, x + 10, y + 70, "No panel activity", theme.muted);
        text(px, w, h, x + 10, y + 84, "Run engine cycle", FAINT);
    }
    rect(px, w, h, x + 1, y + ch - 48, cw - 2, 1, BORDER);
    text(px, w, h, x + 10, y + ch - 38, "NEXT", theme.muted);
    let next = if m.errors > 0 {
        format!("Fix {} error(s)", m.errors)
    } else if view.context.task.is_empty() {
        "Set a task".to_string()
    } else if m.check_streak == 0 {
        "Run engine check".to_string()
    } else {
        "Keep streak alive".to_string()
    };
    let next_color = if m.errors > 0 {
        theme.error
    } else {
        theme.text
    };
    fit_text(px, w, h, x + 10, y + ch - 24, &next, next_color, 1, cw - 20);
}

pub(crate) fn draw_timeline(view: &LiveView, px: &mut [u8], w: usize, h: usize, theme: &Theme) {
    let bg = theme.bg;
    let x = 12usize;
    let y = 302usize;
    let cw = 616usize;
    let ch = 46usize;
    card(px, w, h, x, y, cw, ch, theme.surface, BORDER, bg);
    text(px, w, h, x + 10, y + 8, "TIMELINE", theme.muted);
    let meta = format!(
        "{} events | total {} | dropped {}",
        view.timeline.len(),
        view.timeline.page(None, 2, 1, 12).total,
        view.timeline.dropped()
    );
    text(px, w, h, x + 78, y + 8, &short(&meta, 40), FAINT);
    let legend = [
        ("OK", theme.ok),
        ("ERR", theme.error),
        ("CHG", theme.change),
        ("NEW", theme.new),
    ];
    let mut lx = x + cw - 10;
    for (label, color) in legend.iter().rev() {
        let tw = crate::render_draw::text_w(label, 1);
        lx = lx.saturating_sub(tw);
        text(px, w, h, lx, y + 8, label, *color);
        lx = lx.saturating_sub(10);
        rect(px, w, h, lx, y + 10, 4, 4, *color);
        lx = lx.saturating_sub(8);
    }
    let base_y = y + 34;
    rect(px, w, h, x + 10, base_y, cw - 20, 1, BORDER);
    let events: Vec<_> = view.timeline.events().collect();
    if events.is_empty() {
        text(px, w, h, x + 210, y + 22, "No timeline events yet", FAINT);
        return;
    }
    let start = events.len().saturating_sub(48);
    let shown = &events[start..];
    let track_w = cw - 32;
    let n = shown.len();
    let slot = (track_w / n).max(3);
    let bar_w = slot.saturating_sub(2).clamp(2, 10);
    for (i, event) in shown.iter().enumerate() {
        let bh = (6 + (event.sequence as usize % 12) + if event.role == "error" { 3 } else { 0 })
            .min(18);
        let bx = x + 16 + i * slot + (slot - bar_w) / 2;
        rect(px, w, h, bx, base_y - bh, bar_w, bh, event.color);
    }
    for tick in 0..8 {
        let tx = x + 16 + tick * (track_w / 8);
        rect(px, w, h, tx, base_y + 2, 1, 3, FAINT);
    }
    right_text(
        px,
        w,
        h,
        x + cw - 10,
        y + 22,
        &format!("{} in view", n),
        FAINT,
        1,
    );
}
