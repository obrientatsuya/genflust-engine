//! Live View left rail: black scene index, component palette (drag onto an
//! entity) and the selected entity's numeric fields as editable sheet rows.
use editor_core::{ADDABLE_COMPONENTS, SceneEntityView};
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::live_edit::{ComponentDrag, DragGhost};
use super::live_field::field_control;
use super::live_view::LiveView;
use crate::design_copy as copy;

pub(super) fn left_rail(view: &LiveView, cx: &mut Context<LiveView>) -> impl IntoElement {
    let entities = view
        .scene
        .as_ref()
        .map(|s| s.entities())
        .unwrap_or_default();
    let scene_meta = view
        .scene
        .as_ref()
        .map(|s| s.rel_path().to_string())
        .map(|p| p.rsplit('/').next().unwrap_or(&p).to_string());
    let mut rail = design::rail_panel(212.0).id("live-left").gap_3();
    rail = rail.child(design::rail_header(
        design::Icon::Tower,
        "Scene",
        scene_meta,
    ));
    if view.scene.is_none() {
        rail = rail.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .p_2()
                .bg(rgb(design::INK_DEEP))
                .border_1()
                .border_color(rgb(design::INK_LINE))
                .font_family(design::font_mono())
                .text_xs()
                .text_color(rgb(design::INK_MUTED))
                .child(crate::design_copy::STAMP_INFO)
                .child(crate::design_copy::NO_SCENE),
        );
    } else {
        let rows = entities.iter().enumerate().map(|(index, entity)| {
            let selected = view.selected_entity.as_deref() == Some(entity.key.as_str());
            let key = entity.key.clone();
            let key_click = entity.key.clone();
            let key_drop = entity.key.clone();
            let meta = match &entity.preset {
                Some(preset) if entity.tags.is_empty() => preset.clone(),
                Some(preset) => format!("{preset} | {}", entity.tags.join(" ")),
                None => entity.tags.join(" "),
            };
            div()
                .id(("entity-row", index))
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
                .on_click(cx.listener(move |this: &mut LiveView, _, _, cx| {
                    this.selected_entity = Some(key_click.clone());
                    cx.notify();
                }))
                .on_drop(
                    cx.listener(move |this: &mut LiveView, drag: &ComponentDrag, _, cx| {
                        this.drop_component(&key_drop, drag.name, cx);
                    }),
                )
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
                        .child(if selected {
                            crate::design_copy::SELECT_PREFIX
                        } else {
                            " "
                        }),
                )
                .child(
                    div()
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
                        .flex_shrink_0()
                        .child(key),
                )
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(if selected {
                            design::GOLD_TEXT
                        } else {
                            design::INK_FAINT
                        }))
                        .min_w(px(0.))
                        .truncate()
                        .child(meta),
                )
        });
        rail = rail.child(div().flex().flex_col().gap(px(2.)).children(rows));
    }
    rail = rail.child(rail_rule());
    rail = rail.child(design::rail_header(
        design::Icon::Shield,
        "Components",
        None,
    ));
    let chips = ADDABLE_COMPONENTS.iter().enumerate().map(|(index, name)| {
        let name: &'static str = name;
        div()
            .id(("comp-chip", index))
            .px_2()
            .py(px(3.))
            .border_1()
            .border_color(rgb(design::INK_LINE))
            .bg(rgb(design::INK_RAIL))
            .cursor_move()
            .hover(|style| {
                style
                    .bg(rgb(design::INK_HOVER))
                    .border_color(rgb(design::GOLD))
            })
            .text_xs()
            .font_family(design::font_mono())
            .text_color(rgb(design::INK_MUTED))
            .child(name)
            .on_drag(ComponentDrag { name }, |drag, position, _, cx| {
                cx.new(|_| DragGhost {
                    label: drag.name,
                    position,
                })
            })
    });
    rail = rail.child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(px(4.))
            .children(chips),
    );
    rail = rail.child(rail_rule());
    rail = rail.child(design::rail_header(design::Icon::Book, "Entity", None));
    let selected_entity = view
        .selected_entity
        .as_deref()
        .and_then(|key| entities.iter().find(|e| e.key == key));
    match selected_entity {
        Some(entity) => rail.child(inspector(entity, cx)),
        None => rail.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .font_family(design::font_mono())
                .text_xs()
                .text_color(rgb(design::INK_MUTED))
                .child(crate::design_copy::STAMP_INFO)
                .child(crate::design_copy::SELECT_ENTITY),
        ),
    }
}

fn rail_rule() -> gpui::Div {
    div().h(px(1.)).w_full().bg(rgb(design::INK_LINE))
}

fn inspector(entity: &SceneEntityView, cx: &mut Context<LiveView>) -> impl IntoElement {
    let mut control_id = 0usize;
    let mut panel = div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .child(
            div()
                .text_lg()
                .font_family(design::font_display())
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(design::INK_TEXT))
                .child(entity.key.clone()),
        )
        .child(
            div()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(design::INK_FAINT))
                .truncate()
                .child(match &entity.preset {
                    Some(p) => format!("{} {p} | {}", copy::PRESET, entity.tags.join(" ")),
                    None => entity.tags.join(" "),
                }),
        );
    for component in &entity.components {
        panel = panel.child(
            div()
                .mt_2()
                .pb(px(2.))
                .text_xs()
                .font_family(design::font_mono())
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(design::INK_MUTED))
                .border_b_1()
                .border_color(rgb(design::INK_LINE))
                .child(component.name.clone()),
        );
        for field in &component.fields {
            let id = control_id;
            control_id += 1;
            panel = panel.child(field_control(
                entity.key.as_str(),
                component.name.as_str(),
                field,
                id,
                cx,
            ));
        }
    }
    panel
}
