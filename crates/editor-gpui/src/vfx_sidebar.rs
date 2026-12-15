//! Sidebar do editor de VFX (Linear-like): lista de efeitos, plano de
//! composição em sequência, dependências e diagnósticos com próxima ação.
use editor_core::VfxSession;
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::vfx_view::VfxView;

pub(super) fn sidebar(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let effects: Vec<String> = view
        .workspace
        .files
        .iter()
        .filter_map(|f| f.strip_prefix("vfx/").and_then(|p| p.strip_suffix(".toml")))
        .map(str::to_string)
        .collect();
    let mut panel = div()
        .flex()
        .flex_col()
        .w(px(design::SIDEBAR_W))
        .h_full()
        .p_3()
        .gap_3()
        .bg(rgb(design::PANEL))
        .border_1()
        .border_color(rgb(design::BORDER))
        .text_sm()
        .child(design::section_header(
            "Efeitos",
            Some(format!("{} arquivo(s)", effects.len())),
        ));
    if effects.is_empty() {
        panel = panel.child(design::empty_state(
            "Nenhum vfx/*.toml",
            "Crie vfx/<nome>.toml (ex.: copie examples/vfx/explosion.toml) e abra com engine edit vfx <nome>",
        ));
    } else {
        for (index, name) in effects.into_iter().enumerate() {
            let selected = name == view.session.name;
            let name_for_click = name.clone();
            panel = panel.child(
                div()
                    .id(("vfx-effect", index))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        design::ELEVATED
                    } else {
                        design::PANEL
                    }))
                    .text_color(rgb(if selected {
                        design::TEXT
                    } else {
                        design::TEXT_MUTED
                    }))
                    .on_click(cx.listener(move |this: &mut VfxView, _, _, cx| {
                        this.open_effect(&name_for_click);
                        cx.notify();
                    }))
                    .child(div().w(px(6.)).h(px(6.)).rounded_sm().bg(rgb(if selected {
                        design::ACCENT
                    } else {
                        design::TEXT_FAINT
                    })))
                    .child(name),
            );
        }
    }
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        "Composição",
        Some("ordem por delay".into()),
    ));
    let plan = view.session.composition_plan();
    if plan.is_empty() {
        panel = panel.child(
            div()
                .text_xs()
                .text_color(rgb(design::TEXT_MUTED))
                .child("Sem componentes"),
        );
    } else {
        for step in plan {
            let domain_color = if step.domain == "simulation" {
                design::WARN
            } else {
                design::OK
            };
            panel = panel.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(design::SURFACE))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_xs().text_color(rgb(design::TEXT)).child(format!(
                                "{}. {} +{:.2}s",
                                step.order + 1,
                                step.kind,
                                step.delay
                            )))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(design::TEXT_FAINT))
                                    .child(step.detail),
                            ),
                    )
                    .child(design::badge(step.domain, domain_color)),
            );
        }
    }
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header("Dependências", None));
    let deps = view.session.dependencies();
    panel = panel.child(design::field_row(
        "audio",
        if deps.needs_audio {
            format!("{} som(ns)", deps.sounds.len())
        } else {
            "não exige".into()
        },
        if deps.needs_audio {
            design::INFO
        } else {
            design::TEXT_MUTED
        },
    ));
    panel = panel.child(design::field_row(
        "texturas",
        if deps.textures.is_empty() {
            "—".into()
        } else {
            deps.textures.join(", ")
        },
        design::TEXT_MUTED,
    ));
    panel = panel.child(design::field_row(
        "tween",
        deps.tween_property.unwrap_or_else(|| "—".into()),
        design::TEXT_MUTED,
    ));
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        "Diagnósticos",
        Some(format!("{}", view.session.issues.len())),
    ));
    if view.session.issues.is_empty() {
        panel = panel.child(design::badge("ok", design::OK));
    } else {
        for issue in view.session.issues.iter().take(4) {
            panel = panel.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(design::SURFACE))
                    .border_1()
                    .border_color(rgb(design::ERR))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(design::ERR))
                            .child(format!("{}: {}", issue.code, issue.msg)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(design::TEXT_MUTED))
                            .child(format!("fix: {}", issue.fix)),
                    ),
            );
        }
    }
    panel
}

pub(super) fn cost_kpis(session: &VfxSession) -> impl IntoElement {
    let cost = session.preview_cost();
    let deps = session.dependencies();
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(design::kpi(
            "duração",
            format!("{:.2}s", session.preview_duration()),
            design::TEXT,
        ))
        .child(design::kpi(
            "partículas",
            format!("{}/{}", cost.particles, cost.particle_capacity),
            if cost.saturated() {
                design::WARN
            } else {
                design::OK
            },
        ))
        .child(design::kpi(
            "emissores",
            format!("{}", session.doc.emitters.len()),
            design::INFO,
        ))
        .child(design::kpi(
            "domínio",
            session
                .screen_domain()
                .map(|d| d.label())
                .unwrap_or("presentation"),
            if session.affects_simulation() {
                design::WARN
            } else {
                design::INFO
            },
        ))
        .child(design::kpi(
            "deps",
            format!("{} sons / {} tex", deps.sounds.len(), deps.textures.len()),
            design::TEXT_MUTED,
        ))
}
