//! Scene editor left rail: searchable outliner, preset insertion palette and
//! editor-only spawn/logic/audio markers.
use editor_core::SceneDoc;
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::scene_view::SceneView;
use crate::design_copy as copy;

pub(super) fn left_rail(view: &SceneView, cx: &mut Context<SceneView>) -> impl IntoElement {
    let entities = view.doc.search_entities(&view.search);
    let selected = view.selected.clone();
    let markers = view.doc.markers();
    let mut rail = design::rail_panel(212.0).id("scene-left").gap_3();
    rail = rail.child(design::rail_header(
        design::Icon::Book,
        "Outliner",
        Some(format!("{}", view.doc.entities().len())),
    ));
    let search_text = if view.search.is_empty() {
        copy::SEARCH_HINT.to_string()
    } else {
        format!("{}_", view.search)
    };
    rail = rail.child(
        div()
            .id("scene-search")
            .w_full()
            .px_2()
            .py(px(4.))
            .bg(rgb(design::INK_DEEP))
            .border_1()
            .border_color(rgb(if view.search_focus {
                design::GOLD
            } else {
                design::INK_LINE
            }))
            .font_family(design::font_mono())
            .text_xs()
            .text_color(rgb(if view.search.is_empty() && !view.search_focus {
                design::INK_FAINT
            } else {
                design::INK_TEXT
            }))
            .cursor_pointer()
            .child(search_text)
            .on_click(cx.listener(|this: &mut SceneView, _, _, cx| {
                this.search_focus = true;
                cx.notify();
            })),
    );
    if entities.is_empty() {
        rail = rail.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .font_family(design::font_mono())
                .text_xs()
                .text_color(rgb(design::INK_MUTED))
                .child(crate::design_copy::STAMP_INFO)
                .child(crate::design_copy::NO_MATCH),
        );
    } else {
        let rows = entities.into_iter().enumerate().map(|(index, entity)| {
            let is_selected = selected.as_deref() == Some(entity.key.as_str());
            let key = entity.key.clone();
            let meta = match &entity.preset {
                Some(preset) => format!("{preset} | {}", entity.tags.join(" ")),
                None => entity.tags.join(" "),
            };
            div()
                .id(("scene-entity-row", index))
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .w_full()
                .px_1()
                .py(px(4.))
                .cursor_pointer()
                .bg(rgb(if is_selected {
                    design::GOLD
                } else {
                    design::INK_RAIL
                }))
                .hover(|style| {
                    style.bg(rgb(if is_selected {
                        design::GOLD_HOVER
                    } else {
                        design::INK_HOVER
                    }))
                })
                .on_click(cx.listener(move |this: &mut SceneView, _, _, cx| {
                    this.selected = Some(key.clone());
                    this.search_focus = false;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_shrink_0()
                        .font_family(design::font_mono())
                        .text_xs()
                        .text_color(rgb(if is_selected {
                            design::GOLD_TEXT
                        } else {
                            design::INK_FAINT
                        }))
                        .child(if is_selected {
                            crate::design_copy::SELECT_PREFIX
                        } else {
                            " "
                        }),
                )
                .child(
                    div()
                        .text_sm()
                        .font_family(design::font_display())
                        .font_weight(if is_selected {
                            FontWeight::BOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(rgb(if is_selected {
                            design::GOLD_TEXT
                        } else {
                            design::INK_TEXT
                        }))
                        .flex_shrink_0()
                        .child(entity.key),
                )
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(if is_selected {
                            design::GOLD_TEXT
                        } else {
                            design::INK_FAINT
                        }))
                        .truncate()
                        .min_w(px(0.))
                        .child(meta),
                )
        });
        rail = rail.child(div().flex().flex_col().gap(px(2.)).children(rows));
    }
    rail = rail.child(rule());
    rail = rail.child(design::rail_header(
        design::Icon::RuneStone,
        copy::INSERT_PRESET,
        None,
    ));
    let chips = SceneDoc::preset_names()
        .iter()
        .enumerate()
        .map(|(index, preset)| {
            let preset = *preset;
            div()
                .id(("scene-preset", index))
                .px_2()
                .py(px(3.))
                .border_1()
                .border_color(rgb(design::INK_LINE))
                .bg(rgb(design::INK_RAIL))
                .cursor_pointer()
                .hover(|style| {
                    style
                        .bg(rgb(design::INK_HOVER))
                        .border_color(rgb(design::GOLD))
                })
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(design::INK_MUTED))
                .child(preset)
                .on_click(cx.listener(move |this: &mut SceneView, _, _, cx| {
                    this.search_focus = false;
                    this.insert_preset(preset, cx);
                }))
        });
    rail = rail.child(
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(px(4.))
            .children(chips),
    );
    rail = rail.child(rule());
    rail = rail.child(design::rail_header(
        design::Icon::Compass,
        "Markers",
        Some(format!("{}", markers.len())),
    ));
    let marker_rows = markers.into_iter().map(|marker| {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_2()
            .w_full()
            .text_xs()
            .font_family(design::font_mono())
            .child(
                div()
                    .text_color(rgb(design::INK_MUTED))
                    .truncate()
                    .child(marker.key),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_color(rgb(match marker.kind {
                        "spawn" => design::GOLD,
                        "audio" => design::MARKER,
                        _ => design::INK_FAINT,
                    }))
                    .child(format!(
                        "{} {},{}",
                        marker.kind, marker.x as i64, marker.y as i64
                    )),
            )
    });
    rail.child(div().flex().flex_col().gap(px(2.)).children(marker_rows))
}

fn rule() -> gpui::Div {
    div().h(px(1.)).w_full().bg(rgb(design::INK_LINE))
}
