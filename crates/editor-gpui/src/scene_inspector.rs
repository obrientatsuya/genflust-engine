//! Scene inspector shell: selected entity header and scrollable sections.
use editor_core::SceneEntityView;
use gpui::{
    Context, FontWeight, IntoElement, ParentElement, Stateful, Styled, div, prelude::*, px, rgb,
};

use super::design;
use super::scene_inspector_components::{add_component_section, components_section};
use super::scene_inspector_relations::{messages_section, references_section, relations_section};
use super::scene_view::SceneView;
use crate::design_copy as copy;
pub(super) fn inspector(view: &SceneView, cx: &mut Context<SceneView>) -> impl IntoElement {
    let entity = view
        .selected
        .as_deref()
        .and_then(|key| view.doc.entity(key));
    let all_entities = view.doc.entities();
    let mut content = div().flex().flex_col().gap_3().w_full().flex_shrink_0();
    match entity {
        None => {
            let empty_scene = all_entities.is_empty();
            let label = if empty_scene {
                crate::design_copy::ADD_PLAYER
            } else {
                crate::design_copy::SELECT_FIRST
            };
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_2()
                    .child(design::ascii_art(
                        crate::design_ascii::EMPTY_SCENE,
                        design::TEXT_MUTED,
                    ))
                    .child(
                        design::icon_button(
                            "scene-empty-act",
                            if empty_scene {
                                design::Icon::RuneStone
                            } else {
                                design::Icon::Compass
                            },
                            label,
                            design::ButtonKind::Primary,
                        )
                        .on_click(cx.listener(
                            move |this: &mut SceneView, _, _, cx| {
                                if empty_scene {
                                    this.insert_preset("player", cx);
                                } else {
                                    this.selected = this
                                        .doc
                                        .entities()
                                        .into_iter()
                                        .next()
                                        .map(|entity| entity.key);
                                    this.ensure_selection();
                                }
                                cx.notify();
                            },
                        )),
                    ),
            );
        }
        Some(entity) => {
            content = content
                .child(entity_header(&entity))
                .child(components_section(view, &entity, cx))
                .child(add_component_section(view, &entity, cx))
                .child(relations_section(view, &entity, &all_entities, cx))
                .child(references_section(view, &entity, &all_entities, cx))
                .child(messages_section(view, &entity, &all_entities, cx));
        }
    }
    div()
        .id("scene-inspector")
        .flex()
        .flex_col()
        .w(px(300.))
        .h_full()
        .flex_shrink_0()
        .bg(rgb(design::PANEL))
        .border_l_1()
        .border_color(rgb(design::BORDER))
        .text_sm()
        .child(
            div()
                .id("scene-inspector-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .p_3()
                .overflow_y_scroll()
                .child(content),
        )
}

fn entity_header(entity: &SceneEntityView) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .text_lg()
                .font_family(design::font_display())
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(design::TEXT))
                .child(entity.key.clone()),
        )
        .child(
            div()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(design::TEXT_FAINT))
                .child(match &entity.preset {
                    Some(preset) => {
                        format!("{} {preset} | {}", copy::PRESET, entity.tags.join(" "))
                    }
                    None => entity.tags.join(" "),
                }),
        )
}

pub(super) fn tiny(id: impl Into<gpui::ElementId>, label: &'static str) -> Stateful<gpui::Div> {
    design::button(id, label, design::ButtonKind::Ghost)
        .h(px(20.))
        .px_1()
}
