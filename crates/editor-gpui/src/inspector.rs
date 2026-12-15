//! Sprite inspector: plain label/value rows, metadata, palette and
//! semantic diagnostics on warm paper.
use std::collections::BTreeSet;

use editor_core::ShellState;
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::view::EditorView;

pub(super) fn inspector_panel(
    shell: &ShellState,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let doc = &shell.document;
    let meta = &doc.meta;
    let used: BTreeSet<u8> = doc.pixels.iter().copied().filter(|p| *p < 32).collect();
    let palette_swatches = (0..32usize).map(|index| {
        let c = shell.session.doc.palette.colors[index];
        let color = (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b);
        let selected = shell.session.color as usize == index;
        div()
            .id(("insp-color", index))
            .w(px(15.))
            .h(px(15.))
            .cursor_pointer()
            .bg(rgb(color))
            .border_1()
            .border_color(rgb(if selected {
                design::TEXT
            } else {
                design::BORDER
            }))
            .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                this.shell.set_color(index as u8);
                cx.notify();
            }))
    });
    let pivot = meta
        .pivot
        .map(|p| format!("{},{}", p[0], p[1]))
        .unwrap_or_else(|| "-".into());
    let hitbox = meta
        .hitbox
        .map(|h| format!("{},{},{},{}", h[0], h[1], h[2], h[3]))
        .unwrap_or_else(|| "-".into());
    let animations = if meta.animations.is_empty() {
        "-".into()
    } else {
        meta.animations
            .iter()
            .map(|a| format!("{}:{}-{}@{}", a.name, a.from, a.to, a.fps))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let diag = if let Some(err) = &shell.last_error {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .rounded(px(6.))
            .bg(rgb(design::ERR_BG))
            .child(design::tag("Error", design::Tone::Err))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(design::ERR))
                    .child(err.clone()),
            )
    } else if shell.diagnostics.is_empty() {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .rounded(px(6.))
            .bg(rgb(design::OK_BG))
            .child(design::tag("OK", design::Tone::Ok))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(design::OK))
                    .child("No reference diagnostics"),
            )
    } else {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .rounded(px(6.))
            .bg(rgb(design::WARN_BG))
            .child(design::tag(
                format!("{} diagnostic(s)", shell.diagnostics.len()),
                design::Tone::Warn,
            ))
            .children(shell.diagnostics.iter().take(4).map(|d| {
                div()
                    .text_xs()
                    .text_color(rgb(design::WARN))
                    .child(d.clone())
            }))
    };
    div()
        .id("inspector")
        .flex()
        .flex_col()
        .w(px(design::INSPECTOR_W))
        .h_full()
        .p_4()
        .gap_4()
        .overflow_y_scroll()
        .bg(rgb(design::PANEL))
        .border_l_1()
        .border_color(rgb(design::BORDER))
        .text_sm()
        .child(design::section_header(
            "Sprite",
            Some(format!(
                "rev {}",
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
                    design::TEXT,
                ))
                .child(design::field_row(
                    "layers",
                    shell.session.layer_count().to_string(),
                    design::TEXT,
                ))
                .child(design::field_row(
                    "frames",
                    shell.session.frame_count().to_string(),
                    design::TEXT,
                ))
                .child(design::field_row(
                    "colours",
                    format!("{} used", used.len()),
                    design::TEXT,
                ))
                .child(design::field_row(
                    "history",
                    format!("{} undo", shell.session.history.undo_count()),
                    design::TEXT,
                )),
        )
        .child(design::section_header("Metadata", Some(doc.name.clone())))
        .child(
            div()
                .flex()
                .flex_col()
                .child(design::field_row(
                    "sidecar",
                    format!("frames {} / fps {}", meta.frames, meta.fps),
                    design::TEXT,
                ))
                .child(design::field_row("pivot", pivot, design::TEXT))
                .child(design::field_row("hitbox", hitbox, design::TEXT))
                .child(design::field_row(
                    "tags",
                    if meta.tags.is_empty() {
                        "-".into()
                    } else {
                        meta.tags.join(", ")
                    },
                    design::TEXT,
                ))
                .child(design::field_row("animations", animations, design::TEXT))
                .child(design::field_row(
                    "sockets / slices",
                    format!("{} / {}", meta.sockets.len(), meta.slices.len()),
                    design::TEXT,
                )),
        )
        .child(design::section_header(
            "Project palette",
            Some(format!("{} / 32", used.len())),
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .children(palette_swatches),
        )
        .child(design::section_header("Diagnostics", None))
        .child(diag)
}
