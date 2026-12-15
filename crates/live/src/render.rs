//! Preview visual headless do Live View (layout inspirado em Linear/Zed e
//! guiado por RCD: KPI acionável no topo-esquerdo, hierarquia de atenção,
//! estados vazios com próxima ação, cor+ícone consistentes). Desenha o
//! dashboard fora do framebuffer do jogo (R9).
use api::PanelContext;
use gfx::Palette;

use crate::LiveView;
use crate::render_draw::{rect, role_color, short, text};
use crate::spec::Category;

const BORDER: u8 = 4;

pub fn render_dashboard(view: &LiveView, width: usize, height: usize) -> Vec<u8> {
    let w = width.max(320);
    let h = height.max(180);
    let theme = view.theme();
    let mut pixels = vec![theme.bg; w * h];
    rect(&mut pixels, w, h, 0, 0, w, 22, theme.surface);
    rect(&mut pixels, w, h, 0, 22, w, 1, BORDER);
    text(&mut pixels, w, h, 8, 7, "GENFLUST / LIVE VIEW", theme.text);
    let task = if view.context.task.is_empty() {
        "sem tarefa"
    } else {
        view.context.task.as_str()
    };
    text(&mut pixels, w, h, w / 2, 7, &short(task, 28), theme.muted);
    let mode = if view.sound.enabled {
        "som on"
    } else {
        "som off"
    };
    let status = format!("{} calm {} {}", theme.name, view.calm, mode);
    text(
        &mut pixels,
        w,
        h,
        w.saturating_sub(status.len() * 6 + 8),
        7,
        &short(&status, 28),
        theme.accent,
    );

    let left_w = 212.min(w / 2);
    rect(
        &mut pixels,
        w,
        h,
        8,
        30,
        left_w,
        h.saturating_sub(38),
        theme.surface,
    );
    rect(&mut pixels, w, h, 8, 30, left_w, 1, BORDER);
    let m = &view.metrics;
    text(&mut pixels, w, h, 14, 36, "FOCO AGORA", theme.accent);
    let kpi = format!(
        "checks {}x testes {}ok {}x",
        m.check_streak, m.tests_passed, m.tests_failed
    );
    text(&mut pixels, w, h, 14, 48, &short(&kpi, 31), theme.ok);
    let kpi2 = format!(
        "ciclos/min {} tarefas {} erros {}",
        m.cycles_per_minute(),
        m.task_done,
        m.errors
    );
    text(&mut pixels, w, h, 14, 60, &short(&kpi2, 31), theme.text);

    let panels = view.registry.render_panels(&PanelContext {
        theme: theme.name.clone(),
        calm: view.calm,
        tick: view.context.tick,
        task: view.context.task.clone(),
        revision: view.context.revision.clone(),
    });
    let mut y = 78usize;
    for (panel_id, lines) in &panels {
        if y + 12 > h.saturating_sub(100) {
            break;
        }
        text(
            &mut pixels,
            w,
            h,
            14,
            y,
            &format!("[{}]", panel_id),
            theme.muted,
        );
        y += 10;
        if lines.is_empty() {
            text(
                &mut pixels,
                w,
                h,
                20,
                y,
                "sem eventos ainda — rode engine cycle",
                theme.muted,
            );
            y += 11;
            continue;
        }
        for line in lines.iter().rev().take(4) {
            if y + 10 > h.saturating_sub(100) {
                break;
            }
            let color = role_color(view, line.role);
            let msg = format!("{} {} t{}", line.icon, line.title, line.tick);
            text(&mut pixels, w, h, 20, y, &short(&msg, 31), color);
            y += 10;
        }
        y += 4;
    }

    let main_x = left_w + 18;
    let main_w = w.saturating_sub(main_x + 10);
    rect(
        &mut pixels,
        w,
        h,
        main_x,
        30,
        main_w,
        h.saturating_sub(130),
        theme.surface,
    );
    rect(&mut pixels, w, h, main_x, 30, main_w, 1, BORDER);
    text(
        &mut pixels,
        w,
        h,
        main_x + 8,
        38,
        "FEED DE OBSERVACAO",
        theme.accent,
    );
    if view.feed().is_empty() {
        text(
            &mut pixels,
            w,
            h,
            main_x + 8,
            54,
            "Nenhum evento ainda. Rode engine cycle para ver feedback.",
            theme.muted,
        );
    } else {
        let mut fy = 52usize;
        for item in view.feed().iter().rev().take(8) {
            if fy + 10 > h.saturating_sub(100) {
                break;
            }
            rect(
                &mut pixels,
                w,
                h,
                main_x + 8,
                fy,
                main_w.saturating_sub(16),
                10,
                theme.bg,
            );
            rect(&mut pixels, w, h, main_x + 8, fy, 3, 10, item.color);
            let line = format!("{} {} [{}]", item.icon, item.label, item.category);
            text(
                &mut pixels,
                w,
                h,
                main_x + 16,
                fy + 1,
                &short(&line, 58),
                theme.text,
            );
            fy += 12;
        }
    }
    let fx_line = view
        .effects()
        .last()
        .map(|e| format!("efeito ativo: {} {} ({}ms)", e.icon, e.role, e.remaining_ms))
        .unwrap_or_else(|| "sem efeito ativo (moldura limpa)".into());
    text(
        &mut pixels,
        w,
        h,
        main_x + 8,
        h.saturating_sub(114),
        &fx_line,
        theme.muted,
    );

    let tl_y = h.saturating_sub(88);
    rect(
        &mut pixels,
        w,
        h,
        8,
        tl_y,
        w.saturating_sub(16),
        80,
        theme.surface,
    );
    rect(&mut pixels, w, h, 8, tl_y, w.saturating_sub(16), 1, BORDER);
    let checks = view.timeline.page(Some(Category::Check), 2, 1, 12);
    let all = view.timeline.page(None, 2, 1, 12);
    let title = format!(
        "TIMELINE {} eventos (check {}, total {}, dropped {})",
        view.timeline.len(),
        checks.total,
        all.total,
        view.timeline.dropped()
    );
    text(
        &mut pixels,
        w,
        h,
        14,
        tl_y + 6,
        &short(&title, 70),
        theme.accent,
    );
    let mut bx = 14usize;
    let bar_w = (w.saturating_sub(28) / view.timeline.len().max(1)).clamp(3, 18);
    for event in view.timeline.events() {
        if bx + bar_w >= w.saturating_sub(8) || tl_y + 30 >= h {
            break;
        }
        let bh = 10 + (event.sequence as usize % 18);
        let height_bar = bh.min(32);
        rect(
            &mut pixels,
            w,
            h,
            bx,
            tl_y + 56 - height_bar,
            bar_w.saturating_sub(1).max(1),
            height_bar,
            event.color,
        );
        bx += bar_w;
    }
    text(
        &mut pixels,
        w,
        h,
        14,
        tl_y + 66,
        "zoom agrupa eventos; verde=ok vermelho=erro amarelo=mudanca azul=novo",
        theme.muted,
    );
    pixels
}

pub fn save_dashboard(
    view: &LiveView,
    width: usize,
    height: usize,
    out: &std::path::Path,
) -> Result<(), api::EngineError> {
    let pixels = render_dashboard(view, width, height);
    gfx::write_indexed_png(width, height, &pixels, &Palette::default(), out)
}
