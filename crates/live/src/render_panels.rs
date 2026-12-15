//! Headless HUD left session column and center event stream (640x360).
use crate::LiveView;
use crate::render_draw::{card, fit_text, rect, right_text, role_glyph, short, text, text_scaled};
use crate::theme::Theme;

const BORDER: u8 = 4;
const FAINT: u8 = 7;

pub(crate) fn draw_left(view: &LiveView, px: &mut [u8], w: usize, h: usize, theme: &Theme) {
    let bg = theme.bg;
    let x = 12usize;
    let y = 46usize;
    let cw = 172usize;
    let ch = 248usize;
    let m = &view.metrics;
    card(px, w, h, x, y, cw, ch, theme.surface, BORDER, bg);
    text(px, w, h, x + 10, y + 10, "SESSION", theme.muted);
    right_text(
        px,
        w,
        h,
        x + cw - 10,
        y + 10,
        &format!("TICK {}", view.context.tick),
        FAINT,
        1,
    );
    rect(px, w, h, x + 1, y + 22, cw - 2, 1, BORDER);
    let rows: [(&str, String, u8); 8] = [
        ("checks streak", format!("{}x", m.check_streak), theme.text),
        (
            "tests ok",
            m.tests_passed.to_string(),
            if m.tests_failed > 0 {
                theme.error
            } else if m.tests_passed > 0 {
                theme.ok
            } else {
                theme.muted
            },
        ),
        (
            "tests failed",
            m.tests_failed.to_string(),
            if m.tests_failed > 0 {
                theme.error
            } else {
                theme.muted
            },
        ),
        (
            "errors",
            m.errors.to_string(),
            if m.errors > 0 {
                theme.error
            } else {
                theme.muted
            },
        ),
        ("tasks done", m.task_done.to_string(), theme.text),
        (
            "cycles / min",
            m.cycles_per_minute().to_string(),
            theme.text,
        ),
        ("events", view.processed_events().to_string(), theme.muted),
        (
            "effects",
            view.effects().len().to_string(),
            if view.effects().is_empty() {
                theme.muted
            } else {
                theme.change
            },
        ),
    ];
    for (i, (label, value, color)) in rows.iter().enumerate() {
        let ry = y + 34 + i * 23;
        if i > 0 {
            rect(px, w, h, x + 10, ry - 5, cw - 20, 1, theme.bg);
        }
        text(px, w, h, x + 10, ry, label, theme.muted);
        right_text(px, w, h, x + cw - 10, ry, value, *color, 1);
    }
    text(
        px,
        w,
        h,
        x + 10,
        y + ch - 18,
        &format!(
            "SOUND {} | CALM {}",
            if view.sound.enabled { "ON" } else { "OFF" },
            if view.calm() { "ON" } else { "OFF" }
        ),
        FAINT,
    );
}

pub(crate) fn draw_center(view: &LiveView, px: &mut [u8], w: usize, h: usize, theme: &Theme) {
    let bg = theme.bg;
    let x = 194usize;
    let y = 46usize;
    let cw = 248usize;
    let ch = 248usize;
    card(px, w, h, x, y, cw, ch, theme.surface, BORDER, bg);
    text(px, w, h, x + 10, y + 10, "EVENT STREAM", theme.muted);
    right_text(
        px,
        w,
        h,
        x + cw - 10,
        y + 10,
        &format!("{} EVENTS", view.processed_events()),
        FAINT,
        1,
    );
    rect(px, w, h, x + 1, y + 22, cw - 2, 1, BORDER);
    let feed: Vec<_> = view.feed().iter().rev().take(9).collect();
    if feed.is_empty() {
        text(px, w, h, x + 14, y + 92, "NO EVENTS YET", theme.text);
        text(
            px,
            w,
            h,
            x + 14,
            y + 110,
            "Run engine check, test or cycle",
            theme.muted,
        );
        text(
            px,
            w,
            h,
            x + 14,
            y + 122,
            "to populate the stream.",
            theme.muted,
        );
        return;
    }
    for (i, item) in feed.iter().enumerate() {
        let ry = y + 30 + i * 23;
        if ry + 22 > y + ch - 4 {
            break;
        }
        rect(px, w, h, x + 10, ry, 2, 14, item.color);
        text(
            px,
            w,
            h,
            x + 18,
            ry + 2,
            &role_glyph(item.role).to_string(),
            item.color,
        );
        let meta = format!("{} T{}", item.category.to_uppercase(), item.tick);
        let meta_color = if i == 0 { item.color } else { FAINT };
        let meta_x = right_text(
            px,
            w,
            h,
            x + cw - 10,
            ry + 4,
            &short(&meta, 12),
            meta_color,
            1,
        );
        let max_w = meta_x.saturating_sub(x + 30).saturating_sub(4);
        fit_text(px, w, h, x + 30, ry + 2, &item.label, theme.text, 1, max_w);
        if i < feed.len() - 1 {
            rect(px, w, h, x + 18, ry + 18, cw - 30, 1, theme.bg);
        }
    }
    if let Some(effect) = view.effects().last() {
        text_scaled(
            px,
            w,
            h,
            x + 10,
            y + ch - 22,
            &format!("FX {}", effect.role.to_uppercase()),
            effect.color,
            1,
        );
    }
}
