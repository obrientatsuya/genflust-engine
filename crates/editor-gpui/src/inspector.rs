//! Sprite inspector: frames/animation, palette, metadata and diagnostics.
use std::collections::BTreeSet;

use gpui::{Context, Div, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::sprite_frames;
use super::sprite_palette;
use super::view::EditorView;
use crate::design_copy as copy;

pub(super) fn inspector_panel(view: &EditorView, cx: &mut Context<EditorView>) -> impl IntoElement {
    let shell = &view.shell;
    let doc = &shell.document;
    let meta = &doc.meta;
    let palette_len = shell.session.doc.palette.colors.len();
    let used: BTreeSet<u8> = doc
        .pixels
        .iter()
        .copied()
        .filter(|p| *p != editor_core::TRANSPARENT && (*p as usize) < palette_len)
        .collect();
    let pivot = meta
        .pivot
        .map(|p| format!("{},{}", p[0], p[1]))
        .unwrap_or_else(|| "-".into());
    let hitbox = meta
        .hitbox
        .map(|h| format!("{},{}", h[2], h[3]))
        .unwrap_or_else(|| "-".into());
    let diag = diagnostics(view);
    div()
        .id("inspector")
        .flex()
        .flex_col()
        .w(px(design::INSPECTOR_W))
        .h_full()
        .flex_shrink_0()
        .bg(rgb(design::PANEL))
        .border_l_1()
        .border_color(rgb(design::BORDER))
        .text_sm()
        .child(
            div()
                .id("inspector-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .p_3()
                .overflow_y_scroll()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .w_full()
                        .flex_shrink_0()
                        .child(workflow_steps(view))
                        .child(sprite_frames::section(view, cx))
                        .child(design::divider_heavy())
                        .child(sprite_palette::section(view, cx))
                        .child(design::divider())
                        .child(design::section_header(
                            "Sprite",
                            Some(format!(
                                "{} {}",
                                copy::REV,
                                doc.revision.chars().take(8).collect::<String>()
                            )),
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(design::field_row(
                                    "size",
                                    format!("{}x{}", doc.width, doc.height),
                                    design::Tone::Neutral,
                                ))
                                .child(design::field_row(
                                    "layers",
                                    shell.session.layer_count().to_string(),
                                    design::Tone::Neutral,
                                ))
                                .child(design::field_row(
                                    "frames",
                                    shell.session.frame_count().to_string(),
                                    design::Tone::Neutral,
                                ))
                                .child(design::field_row(
                                    "colours",
                                    format!(
                                        "{} {} / {} {}",
                                        used.len(),
                                        copy::USED,
                                        palette_len,
                                        copy::IN_PALETTE
                                    ),
                                    design::Tone::Neutral,
                                ))
                                .child(design::field_row(
                                    "history",
                                    format!(
                                        "{} {}",
                                        shell.session.history.undo_count(),
                                        copy::UNDO
                                    ),
                                    design::Tone::Neutral,
                                ))
                                .child(design::field_row(
                                    "sidecar",
                                    format!(
                                        "{} {} / {} {}",
                                        copy::FRAMES,
                                        meta.frames,
                                        copy::FPS,
                                        meta.fps
                                    ),
                                    design::Tone::Neutral,
                                ))
                                .child(design::field_row("pivot", pivot, design::Tone::Neutral))
                                .child(design::field_row(
                                    copy::HITBOX_WH,
                                    hitbox,
                                    design::Tone::Neutral,
                                ))
                                .child(design::field_row(
                                    "tags",
                                    if meta.tags.is_empty() {
                                        "-".into()
                                    } else {
                                        meta.tags.join(", ")
                                    },
                                    design::Tone::Neutral,
                                ))
                                .child(design::field_row(
                                    copy::SOCKETS_SLICES,
                                    format!("{} / {}", meta.sockets.len(), meta.slices.len()),
                                    design::Tone::Neutral,
                                )),
                        )
                        .child(design::section_header("Diagnostics", None))
                        .child(diag),
                ),
        )
}

/// Four numbered affordances `[1]..[4]`; the current step is inverted
/// (black block, white ink). No explanatory sentence.
fn workflow_steps(view: &EditorView) -> Div {
    let current = if view.anim_index.is_some() {
        3
    } else if view.shell.session.frame_count() > 1 {
        2
    } else {
        1
    };
    let steps = [
        ("1", crate::design_copy::DRAW),
        ("2", crate::design_copy::FRAMES),
        ("3", crate::design_copy::PLAY),
        ("4", crate::design_copy::SAVE),
    ];
    let chips = steps.iter().enumerate().map(move |(index, (num, label))| {
        let active = index + 1 == current;
        div()
            .px_1()
            .py(px(1.))
            .bg(rgb(if active {
                design::ACCENT
            } else {
                design::SURFACE
            }))
            .border_1()
            .border_color(rgb(if active {
                design::ACCENT
            } else {
                design::BORDER
            }))
            .font_family(design::font_mono())
            .text_xs()
            .font_weight(if active {
                gpui::FontWeight::BOLD
            } else {
                gpui::FontWeight::NORMAL
            })
            .text_color(rgb(if active {
                design::ACCENT_TEXT
            } else {
                design::TEXT_MUTED
            }))
            .child(format!("[{num}] {label}"))
    });
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .p_2()
        .bg(rgb(design::SURFACE))
        .border_1()
        .border_color(rgb(design::BORDER))
        .children(chips)
}

fn diagnostics(view: &EditorView) -> Div {
    let shell = &view.shell;
    if let Some(err) = &shell.last_error {
        return div()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .bg(rgb(design::ERR_BG))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(design::icon_glyph(design::Icon::Skull, design::ERR))
                    .child(design::tag("Error", design::Tone::Err)),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(design::ERR))
                    .child(err.clone()),
            );
    }
    if shell.diagnostics.is_empty() {
        return div()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .bg(rgb(design::OK_BG))
            .child(design::tag("OK", design::Tone::Ok))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(design::OK))
                    .child(crate::design_copy::NO_DIAGNOSTICS),
            );
    }
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .bg(rgb(design::WARN_BG))
        .child(design::tag(
            format!("{} {}", shell.diagnostics.len(), copy::DIAGNOSTICS),
            design::Tone::Warn,
        ))
        .children(shell.diagnostics.iter().take(4).map(|d| {
            div()
                .text_xs()
                .text_color(rgb(design::WARN))
                .child(d.clone())
        }))
}
