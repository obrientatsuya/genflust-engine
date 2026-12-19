//! Animation playback preview surface for the sprite inspector.
use gpui::{App, Bounds, Div, ParentElement, Styled, Window, canvas, div, px, rgb};

use super::design;
use super::sprite_widgets::{hint, session_colors};
use super::view::EditorView;
use crate::canvas_fit;

pub(super) fn animation_preview(view: &EditorView) -> Div {
    let session = &view.shell.session;
    let anim_name = view
        .anim_index
        .and_then(|idx| session.doc.meta.animations.get(idx))
        .map(|anim| anim.name.clone());
    let preview = session
        .preview_at_tick(anim_name.as_deref(), view.anim_tick)
        .ok()
        .map(|tl| {
            (
                tl.preview.width,
                tl.preview.height,
                tl.preview.pixels,
                tl.sample.frame,
            )
        })
        .unwrap_or_else(|| {
            (
                session.width(),
                session.height(),
                session.composite_active(),
                session.active_frame as u32,
            )
        });
    let (width, height, pixels, frame) = preview;
    let colors = session_colors(session);
    let surface = canvas(
        |_: Bounds<gpui::Pixels>, _: &mut Window, _: &mut App| {},
        move |bounds, (), window, _| {
            canvas_fit::paint_fit(
                window,
                bounds,
                width,
                height,
                &pixels,
                &colors,
                design::SURFACE,
            );
        },
    )
    .w(px(72.))
    .h(px(72.));
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .child(
            div()
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(design::BORDER_STRONG))
                .overflow_hidden()
                .child(surface),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT))
                        .child(format!(
                            "{} | frame {} | tick {}",
                            anim_name.as_deref().unwrap_or("all frames"),
                            frame + 1,
                            view.anim_tick
                        )),
                )
                .child(hint("Loop and fps come from the animation metadata.")),
        )
}
