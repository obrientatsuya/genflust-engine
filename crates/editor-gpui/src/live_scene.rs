//! Live View left rail: scene entity list (selection + component drop
//! targets), draggable component palette and plain property inspector.
use editor_core::{ADDABLE_COMPONENTS, SceneEntityView};
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::live_edit::{ComponentDrag, DragGhost};
use super::live_field::field_control;
use super::live_view::LiveView;

pub(super) fn left_rail(view: &LiveView, cx: &mut Context<LiveView>) -> impl IntoElement {
    let entities = view
        .scene
        .as_ref()
        .map(|s| s.entities())
        .unwrap_or_default();
    let scene_meta = view.scene.as_ref().map(|s| s.rel_path().to_string());
    let mut rail = div()
        .id("live-left")
        .flex()
        .flex_col()
        .w(px(200.))
        .h_full()
        .p_3()
        .gap_4()
        .overflow_y_scroll()
        .bg(rgb(design::PANEL))
        .border_r_1()
        .border_color(rgb(design::BORDER));
    rail = rail.child(design::section_header("Scene", scene_meta));
    if view.scene.is_none() {
        rail = rail.child(design::empty_state(
            "No scene file",
            "This project runs from main.luau",
        ));
    } else {
        let rows = entities.iter().enumerate().map(|(index, entity)| {
            let selected = view.selected_entity.as_deref() == Some(entity.key.as_str());
            let key = entity.key.clone();
            let key_click = entity.key.clone();
            let key_drop = entity.key.clone();
            let meta = match &entity.preset {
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
                .py(px(3.))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(design::HOVER)))
                .on_click(cx.listener(move |this: &mut LiveView, _, _, cx| {
                    this.selected_entity = Some(key_click.clone());
                    cx.notify();
                }))
                .on_drop(
                    cx.listener(move |this: &mut LiveView, drag: &ComponentDrag, _, cx| {
                        this.drop_component(&key_drop, drag.name, cx);
                    }),
                )
                .child(div().w(px(2.)).h(px(14.)).bg(rgb(if selected {
                    design::TEXT
                } else {
                    design::PANEL
                })))
                .child(
                    div()
                        .text_sm()
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .child(key),
                )
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_FAINT))
                        .child(meta),
                )
        });
        rail = rail.child(div().flex().flex_col().children(rows));
    }
    rail = rail.child(design::divider());
    rail = rail.child(design::section_header("Components", None));
    let chips = ADDABLE_COMPONENTS.iter().enumerate().map(|(index, name)| {
        let name: &'static str = name;
        div()
            .id(("comp-chip", index))
            .px_2()
            .py_1()
            .rounded(px(5.))
            .border_1()
            .border_color(rgb(design::BORDER))
            .bg(rgb(design::SURFACE))
            .cursor_move()
            .hover(|style| {
                style
                    .bg(rgb(design::HOVER))
                    .border_color(rgb(design::BORDER_STRONG))
            })
            .text_xs()
            .font_family(design::font_mono())
            .text_color(rgb(design::TEXT_MUTED))
            .child(name)
            .on_drag(ComponentDrag { name }, |drag, position, _, cx| {
                cx.new(|_| DragGhost {
                    label: drag.name,
                    position,
                })
            })
    });
    rail = rail.child(div().flex().flex_row().flex_wrap().gap_1().children(chips));
    rail = rail.child(design::divider());
    rail = rail.child(design::section_header("Entity", None));
    let selected_entity = view
        .selected_entity
        .as_deref()
        .and_then(|key| entities.iter().find(|e| e.key == key));
    match selected_entity {
        Some(entity) => rail.child(inspector(entity, cx)),
        None => rail.child(
            div()
                .text_xs()
                .text_color(rgb(design::TEXT_MUTED))
                .child("Click an entity in the scene or the game."),
        ),
    }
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
                .font_family(design::font_serif())
                .font_weight(FontWeight::SEMIBOLD)
                .child(entity.key.clone()),
        )
        .child(
            div()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(design::TEXT_FAINT))
                .child(match &entity.preset {
                    Some(p) => format!("preset {p} | {}", entity.tags.join(" ")),
                    None => entity.tags.join(" "),
                }),
        );
    for component in &entity.components {
        panel = panel.child(
            div()
                .mt_2()
                .text_xs()
                .font_family(design::font_mono())
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(design::TEXT_MUTED))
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
