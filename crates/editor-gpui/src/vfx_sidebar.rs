//! VFX rail: effect list, composition plan, dependencies, diagnostics and
//! session-level KPI tiles.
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
        .id("vfx-sidebar")
        .flex()
        .flex_col()
        .w(px(design::SIDEBAR_W))
        .h_full()
        .p_3()
        .gap_3()
        .overflow_y_scroll()
        .bg(rgb(design::PANEL))
        .border_r_1()
        .border_color(rgb(design::BORDER))
        .text_sm();
    panel = panel.child(design::section_header(
        "Effects",
        Some(format!("{} file(s)", effects.len())),
    ));
    if effects.is_empty() {
        panel = panel.child(design::empty_state(
            "No vfx/*.toml yet",
            "Copy examples/vfx/explosion.toml into vfx/ and open engine edit vfx <name>",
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
                    .justify_between()
                    .gap_2()
                    .w_full()
                    .px_2()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        design::ELEVATED
                    } else {
                        design::SURFACE
                    }))
                    .border_1()
                    .border_color(rgb(if selected {
                        design::ACCENT
                    } else {
                        design::BORDER
                    }))
                    .hover(|style| style.bg(rgb(design::HOVER)))
                    .text_color(rgb(if selected {
                        design::TEXT
                    } else {
                        design::TEXT_MUTED
                    }))
                    .on_click(cx.listener(move |this: &mut VfxView, _, _, cx| {
                        this.open_effect(&name_for_click);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(design::status_dot(if selected {
                                design::PINK
                            } else {
                                design::TEXT_FAINT
                            }))
                            .child(name),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(if selected {
                                design::ACCENT
                            } else {
                                design::TEXT_FAINT
                            }))
                            .child(if selected { "●" } else { "TOML" }),
                    ),
            );
        }
    }
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header(
        "Composition",
        Some("ordered by delay".into()),
    ));
    let plan = view.session.composition_plan();
    if plan.is_empty() {
        panel = panel.child(
            div()
                .text_xs()
                .text_color(rgb(design::TEXT_MUTED))
                .child("No components"),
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
                    .flex_col()
                    .gap_1()
                    .w_full()
                    .px_2()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design::SURFACE))
                    .border_1()
                    .border_color(rgb(design::BORDER))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(design::TEXT))
                                    .child(format!(
                                        "{}. {} +{:.2}s",
                                        step.order + 1,
                                        step.kind,
                                        step.delay
                                    )),
                            )
                            .child(design::badge(step.domain, domain_color)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(design::TEXT_FAINT))
                            .child(step.detail),
                    ),
            );
        }
    }
    panel = panel.child(design::divider());
    panel = panel.child(design::section_header("Dependencies", None));
    let deps = view.session.dependencies();
    panel = panel.child(design::field_row(
        "audio",
        if deps.needs_audio {
            format!("{} sound(s)", deps.sounds.len())
        } else {
            "not required".into()
        },
        if deps.needs_audio {
            design::CYAN
        } else {
            design::TEXT_MUTED
        },
    ));
    panel = panel.child(design::field_row(
        "textures",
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
        "Diagnostics",
        Some(format!("{}", view.session.issues.len())),
    ));
    if view.session.issues.is_empty() {
        panel = panel.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .px_2()
                .py_2()
                .rounded_md()
                .bg(rgb(design::SURFACE))
                .border_1()
                .border_color(rgb(design::OK))
                .child(design::status_dot(design::OK))
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(design::OK))
                        .child("ALL CHECKS PASSED"),
                ),
        );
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
                            .font_weight(gpui::FontWeight::BOLD)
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
    let domain = session
        .screen_domain()
        .map(|d| d.label().to_string())
        .unwrap_or_else(|| "presentation".into());
    let domain_color = if session.affects_simulation() {
        design::WARN
    } else {
        design::CYAN
    };
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(design::hero_kpi(
            "Duration",
            format!("{:.2}", session.preview_duration()),
            "s",
            design::PINK,
        ))
        .child(design::hero_kpi(
            "Particles",
            format!("{}", cost.particles),
            &format!("/ {}", cost.particle_capacity),
            if cost.saturated() {
                design::WARN
            } else {
                design::OK
            },
        ))
        .child(design::hero_kpi(
            "Emitters",
            format!("{}", session.doc.emitters.len()),
            "/ 4",
            design::INFO,
        ))
        .child(design::hero_kpi("Domain", domain, "", domain_color))
        .child(design::hero_kpi(
            "Deps",
            format!("{}", deps.sounds.len()),
            &format!("sounds · {} tex", deps.textures.len()),
            design::PURPLE,
        ))
}
