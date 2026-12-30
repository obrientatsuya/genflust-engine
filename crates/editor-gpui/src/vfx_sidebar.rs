//! VFX rail: black effects index, delay-order composition plan,
//! dependencies and diagnostics.
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::vfx_view::VfxView;
use crate::design_copy as copy;

pub(super) fn sidebar(view: &VfxView, cx: &mut Context<VfxView>) -> impl IntoElement {
    let effects: Vec<String> = view
        .workspace
        .files
        .iter()
        .filter_map(|f| f.strip_prefix("vfx/").and_then(|p| p.strip_suffix(".toml")))
        .map(str::to_string)
        .collect();
    let mut panel = design::rail_panel(design::SIDEBAR_W)
        .id("vfx-sidebar")
        .gap_3();
    panel = panel.child(design::rail_header(
        design::Icon::LanternFlame,
        copy::EFFECTS,
        Some(format!("{}", effects.len())),
    ));
    if effects.is_empty() {
        panel = panel.child(
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .p_2()
                .bg(rgb(design::INK_DEEP))
                .border_1()
                .border_color(rgb(design::INK_LINE))
                .child(design::ascii_art(
                    crate::design_ascii::EMPTY_VFX,
                    design::INK_MUTED,
                ))
                .child(
                    design::icon_button(
                        "vfx-empty-fire",
                        design::Icon::Torch,
                        copy::FIRE,
                        design::ButtonKind::OnDarkPrimary,
                    )
                    .on_click(cx.listener(|this: &mut VfxView, _, _, cx| {
                        this.trigger_preview();
                        cx.notify();
                    })),
                ),
        );
    } else {
        let list = effects.into_iter().enumerate().map(|(index, name)| {
            let selected = name == view.session.name;
            let name_for_click = name.clone();
            div()
                .id(("vfx-effect", index))
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .w_full()
                .px_1()
                .py(px(4.))
                .cursor_pointer()
                .bg(rgb(if selected {
                    design::GOLD
                } else {
                    design::INK_RAIL
                }))
                .hover(|style| {
                    style.bg(rgb(if selected {
                        design::GOLD_HOVER
                    } else {
                        design::INK_HOVER
                    }))
                })
                .on_click(cx.listener(move |this: &mut VfxView, _, _, cx| {
                    this.open_effect(&name_for_click);
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_shrink_0()
                        .font_family(design::font_mono())
                        .text_xs()
                        .text_color(rgb(if selected {
                            design::GOLD_TEXT
                        } else {
                            design::INK_FAINT
                        }))
                        .child(if selected { copy::SELECT_PREFIX } else { " " }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_sm()
                        .font_family(design::font_display())
                        .font_weight(if selected {
                            FontWeight::BOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(rgb(if selected {
                            design::GOLD_TEXT
                        } else {
                            design::INK_TEXT
                        }))
                        .child(name),
                )
        });
        panel = panel.child(div().flex().flex_col().gap(px(2.)).children(list));
    }
    panel = panel.child(rail_rule());
    panel = panel.child(design::rail_header(
        design::Icon::CrossedSwords,
        copy::COMPOSITION,
        Some(copy::DELAY_ORDER.into()),
    ));
    let plan = view.session.composition_plan();
    if plan.is_empty() {
        panel = panel.child(
            div()
                .text_xs()
                .text_color(rgb(design::INK_MUTED))
                .child(format!("{} {}", copy::STAMP_INFO, copy::NO_COMPONENTS)),
        );
    } else {
        let rows = plan.into_iter().map(|step| {
            let tone = if step.domain == "simulation" {
                design::Tone::Warn
            } else {
                design::Tone::Neutral
            };
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .w_full()
                .py_2()
                .border_b_1()
                .border_color(rgb(design::INK_LINE))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .w_full()
                        .child(
                            div()
                                .text_xs()
                                .font_family(design::font_display())
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(design::INK_TEXT))
                                .truncate()
                                .child(format!(
                                    "{}. {} +{:.2}s",
                                    step.order + 1,
                                    step.kind,
                                    step.delay
                                )),
                        )
                        .child(design::tag(step.domain, tone)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(design::INK_MUTED))
                        .child(step.detail),
                )
        });
        panel = panel.child(div().flex().flex_col().children(rows));
    }
    panel = panel.child(rail_rule());
    panel = panel.child(design::rail_header(
        design::Icon::Shield,
        copy::DEPENDENCIES,
        None,
    ));
    let deps = view.session.dependencies();
    panel = panel.child(dep_row(
        "audio",
        if deps.needs_audio {
            format!("{} {}", deps.sounds.len(), copy::SOUNDS)
        } else {
            copy::NOT_REQUIRED.into()
        },
        if deps.needs_audio {
            design::MARKER
        } else {
            design::INK_MUTED
        },
    ));
    panel = panel.child(dep_row(
        "textures",
        if deps.textures.is_empty() {
            "-".into()
        } else {
            deps.textures.join(", ")
        },
        design::INK_MUTED,
    ));
    panel = panel.child(dep_row(
        "tween",
        deps.tween_property.unwrap_or_else(|| "-".into()),
        design::INK_MUTED,
    ));
    panel = panel.child(rail_rule());
    panel = panel.child(design::rail_header(
        design::Icon::Skull,
        copy::DIAGNOSTICS,
        Some(format!("{}", view.session.issues.len())),
    ));
    if view.session.issues.is_empty() {
        panel = panel.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(design::tag("OK", design::Tone::Ok))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(design::INK_MUTED))
                        .child(copy::ALL_CHECKS),
                ),
        );
    } else {
        let issues = view.session.issues.iter().take(4).map(|issue| {
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .p_2()
                .mb_2()
                .bg(rgb(design::ERR_BG))
                .border_1()
                .border_color(rgb(design::ERR))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(design::ERR))
                        .child(crate::design_state::diagnostic_head(issue.code, &issue.msg)),
                )
                .child(div().text_xs().text_color(rgb(design::ERR)).child(format!(
                    "{}: {}",
                    copy::FIX,
                    issue.fix
                )))
        });
        panel = panel.child(div().flex().flex_col().children(issues));
    }
    panel
}

fn rail_rule() -> gpui::Div {
    div().h(px(1.)).w_full().bg(rgb(design::INK_LINE))
}

fn dep_row(label: &str, value: String, value_color: u32) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .w_full()
        .py(px(3.))
        .border_b_1()
        .border_color(rgb(design::INK_LINE))
        .child(
            div()
                .text_xs()
                .text_color(rgb(design::INK_FAINT))
                .flex_shrink_0()
                .child(label.to_string()),
        )
        .child(
            div()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(value_color))
                .min_w(px(0.))
                .truncate()
                .child(value),
        )
}
