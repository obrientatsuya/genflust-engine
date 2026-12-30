//! Inspector component cards, field controls with origin/reset and available
//! add-component choices from the schema registry.
use editor_core::{FieldOrigin, SceneEntityView};
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::scene_inspector::tiny;
use super::scene_view::SceneView;
use crate::design_copy as copy;
pub(super) fn components_section(
    view: &SceneView,
    entity: &SceneEntityView,
    cx: &mut Context<SceneView>,
) -> impl IntoElement {
    let key = entity.key.clone();
    let mut section = div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .child(design::section_header(
            "Components",
            Some(format!("{}", entity.components.len())),
        ));
    let mut control = 0usize;
    for (cidx, component) in entity.components.iter().enumerate() {
        let comp_name = component.name.clone();
        let requires = if component.requires.is_empty() {
            None
        } else {
            Some(format!(
                "{} {}",
                copy::REQUIRED_LABEL,
                component.requires.join(",")
            ))
        };
        let id_base = cidx * 1000;
        let key_rm = key.clone();
        let comp_rm = comp_name.clone();
        let key_c = key.clone();
        let comp_c = comp_name.clone();
        let mut card =
            div()
                .flex()
                .flex_col()
                .gap_1()
                .w_full()
                .p_2()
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
                        .w_full()
                        .child(design::section_header(&comp_name, requires))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(tiny(("scene-rm", id_base), "rm").on_click(cx.listener(
                                    move |this: &mut SceneView, _, _, cx| {
                                        let result = this.doc.remove_component(&key_rm, &comp_rm);
                                        this.set_result(result);
                                        cx.notify();
                                    },
                                )))
                                .child(tiny(("scene-rmc", id_base), "rm+deps").on_click(
                                    cx.listener(move |this: &mut SceneView, _, _, cx| {
                                        let result = this
                                            .doc
                                            .remove_component_cascade(&key_c, &comp_c)
                                            .map(|removed| {
                                                format!("{} {}", copy::REMOVED, removed.join(","))
                                            });
                                        this.set_result(result);
                                        cx.notify();
                                    }),
                                )),
                        ),
                );
        for field in &component.fields {
            let id = id_base + control + 1;
            control += 1;
            let mut row = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_1()
                .w_full()
                .py(px(3.))
                .border_b_1()
                .border_color(rgb(design::BORDER))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_xs()
                                .font_family(design::font_mono())
                                .text_color(rgb(design::TEXT))
                                .truncate()
                                .child(field.name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_family(design::font_mono())
                                .text_color(rgb(match field.origin {
                                    FieldOrigin::Explicit => design::WARN,
                                    FieldOrigin::Preset => design::INFO,
                                    FieldOrigin::SchemaDefault => design::TEXT_FAINT,
                                }))
                                .child(field.origin.label()),
                        ),
                );
            let mut controls = div().flex().flex_row().items_center().gap_1();
            if field.numeric {
                let key_f = key.clone();
                let comp_f = comp_name.clone();
                let name_f = field.name.clone();
                let cur: f64 = field.value.parse().unwrap_or(0.0);
                let minus_text = format_value(cur - 1.0);
                let plus_text = format_value(cur + 1.0);
                let key_m = key_f.clone();
                let comp_m = comp_f.clone();
                let name_m = name_f.clone();
                controls = controls
                    .child(
                        tiny(("scene-fminus", id + 1_000_000), "-").on_click(cx.listener(
                            move |this: &mut SceneView, _, _, cx| {
                                let result =
                                    this.doc.set_field(&key_f, &comp_f, &name_f, &minus_text);
                                this.set_result(result);
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::TEXT))
                            .child(field.value.clone()),
                    )
                    .child(
                        tiny(("scene-fplus", id + 2_000_000), "+").on_click(cx.listener(
                            move |this: &mut SceneView, _, _, cx| {
                                let result =
                                    this.doc.set_field(&key_m, &comp_m, &name_m, &plus_text);
                                this.set_result(result);
                                cx.notify();
                            },
                        )),
                    );
            } else {
                controls = controls.child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_MUTED))
                        .truncate()
                        .child(field.value.clone()),
                );
            }
            if field.origin == FieldOrigin::Explicit {
                let key_r = key.clone();
                let comp_r = comp_name.clone();
                let name_r = field.name.clone();
                controls = controls.child(tiny(("scene-reset", id + 3_000_000), "reset").on_click(
                    cx.listener(move |this: &mut SceneView, _, _, cx| {
                        let result = this.doc.restore_default(&key_r, &comp_r, &name_r);
                        this.set_result(result);
                        cx.notify();
                    }),
                ));
            }
            row = row.child(controls);
            card = card.child(row);
        }
        section = section.child(card);
    }
    let _ = view;
    section
}

pub(super) fn add_component_section(
    view: &SceneView,
    entity: &SceneEntityView,
    cx: &mut Context<SceneView>,
) -> impl IntoElement {
    let choices: Vec<_> = view
        .doc
        .component_choices(&entity.key)
        .into_iter()
        .filter(|c| c.available)
        .collect();
    let unavailable: Vec<String> = view
        .doc
        .component_choices(&entity.key)
        .into_iter()
        .filter(|c| !c.available && c.reason.is_some())
        .map(|c| format!("{}: {}", c.name, c.reason.unwrap_or_default()))
        .collect();
    let key = entity.key.clone();
    let chips = choices.into_iter().enumerate().map(|(idx, choice)| {
        let key = key.clone();
        let name = choice.name.clone();
        design::button(
            ("scene-add", idx),
            choice.name.clone(),
            design::ButtonKind::Secondary,
        )
        .h(px(22.))
        .px_2()
        .on_click(cx.listener(move |this: &mut SceneView, _, _, cx| {
            let result = this.doc.add_component(&key, &name);
            this.set_result(result);
            cx.notify();
        }))
    });
    let mut section = div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .child(design::section_header(copy::ADD_COMPONENT, None))
        .child(div().flex().flex_row().flex_wrap().gap_1().children(chips));
    for reason in unavailable.into_iter().take(6) {
        section = section.child(
            div()
                .text_xs()
                .text_color(rgb(design::TEXT_FAINT))
                .child(reason),
        );
    }
    section
}

fn format_value(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value:.2}")
    }
}
