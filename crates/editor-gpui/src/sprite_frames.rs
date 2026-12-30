//! Frames strip, onion skin, playback preview and named animations.
use editor_core::OnionSkin;
use gpui::{
    App, Bounds, Context, Div, ParentElement, Styled, Window, canvas, div, prelude::*, px, rgb,
};

use super::design;
use super::sprite_animations::animations_block;
use super::sprite_preview::animation_preview;
use super::sprite_widgets::{hint, label, session_colors};
use super::view::EditorView;
use crate::canvas_fit;
use crate::design_copy as copy;

pub(super) fn section(view: &EditorView, cx: &mut Context<EditorView>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .w_full()
        .child(frames_block(view, cx))
        .child(design::divider())
        .child(animations_block(view, cx))
}

fn frames_block(view: &EditorView, cx: &mut Context<EditorView>) -> Div {
    let session = &view.shell.session;
    let frame_count = session.frame_count();
    let active = session.active_frame;
    let width = session.width();
    let height = session.height();
    let colors = session_colors(session);
    let thumbs = (0..frame_count).map(|index| {
        let pixels = session.composite(index);
        let colors = colors.clone();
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
        .w(px(44.))
        .h(px(44.));
        let is_active = index == active;
        div()
            .id(("frame-thumb", index))
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Err(err) = this.shell.session.set_active_frame(index) {
                    this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                } else {
                    this.shell.sync_from_session();
                    this.shell.status = format!(
                        "{} {} / {} {}",
                        copy::FRAME,
                        index + 1,
                        this.shell.session.frame_count(),
                        copy::SELECTED
                    );
                }
                cx.notify();
            }))
            .child(
                div()
                    .p_1()
                    .border_1()
                    .border_color(rgb(if is_active {
                        design::ACCENT
                    } else {
                        design::BORDER_STRONG
                    }))
                    .bg(rgb(design::SURFACE))
                    .child(surface),
            )
            .child(
                div()
                    .text_xs()
                    .font_family(design::font_mono())
                    .text_color(rgb(if is_active {
                        design::ACCENT
                    } else {
                        design::TEXT_MUTED
                    }))
                    .child(format!("F{}", index + 1)),
            )
    });
    let ticks = session.frame_duration(active);
    let onion_on = session.onion.enabled;
    let playing = view.anim_playing;
    let play_label = if playing {
        copy::STOP_PREVIEW
    } else {
        copy::PLAY_PREVIEW
    };
    let mut block = div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .child(design::section_header(
            copy::FRAMES,
            Some(format!("{} / {}", active + 1, frame_count)),
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .child(
                    design::button("frame-add", copy::ADD_FRAME, design::ButtonKind::Secondary)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Err(err) = this.shell.session.add_frame() {
                                this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                            }
                            this.shell.sync_from_session();
                            this.shell.status = format!(
                                "{} {} / {}",
                                copy::NEW_FRAME,
                                this.shell.session.active_frame + 1,
                                this.shell.session.frame_count()
                            );
                            cx.notify();
                        })),
                )
                .child(
                    design::button("frame-dup", "Duplicate", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this, _, _, cx| {
                            let cur = this.shell.session.active_frame;
                            if let Err(err) = this.shell.session.duplicate_frame(cur) {
                                this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                            }
                            this.shell.sync_from_session();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    design::button("frame-del", "Delete", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this, _, _, cx| {
                            let cur = this.shell.session.active_frame;
                            if let Err(err) = this.shell.session.remove_frame(cur) {
                                this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                            }
                            this.shell.sync_from_session();
                            cx.notify();
                        }),
                    ),
                ),
        )
        .child(div().flex().flex_row().flex_wrap().gap_2().children(thumbs))
        .child(label(format!(
            "{}: {ticks} {} | {:.1} {}",
            copy::HOLD,
            copy::TICKS,
            60.0 / ticks.max(1) as f32,
            copy::FPS
        )))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .child(
                    design::button(
                        "hold-minus",
                        format!("-1 {}", copy::TICK),
                        design::ButtonKind::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        let frame = this.shell.session.active_frame;
                        let current = this.shell.session.frame_duration(frame);
                        let next = current.saturating_sub(1).max(1);
                        if let Err(err) = this.shell.session.set_frame_duration(frame, next) {
                            this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                        }
                        this.shell.sync_from_session();
                        cx.notify();
                    })),
                )
                .child(
                    design::button(
                        "hold-plus",
                        format!("+1 {}", copy::TICK),
                        design::ButtonKind::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        let frame = this.shell.session.active_frame;
                        let current = this.shell.session.frame_duration(frame);
                        if let Err(err) = this.shell.session.set_frame_duration(frame, current + 1)
                        {
                            this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                        }
                        this.shell.sync_from_session();
                        cx.notify();
                    })),
                )
                .child(
                    design::button(
                        "onion-toggle",
                        format!(
                            "{}: {}",
                            copy::ONION_SKIN,
                            if onion_on { copy::ON } else { copy::OFF }
                        ),
                        if onion_on {
                            design::ButtonKind::Secondary
                        } else {
                            design::ButtonKind::Ghost
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.shell.session.set_onion(OnionSkin {
                            enabled: !onion_on,
                            prev: 1,
                            next: 1,
                        });
                        this.shell.status = format!(
                            "{} {}",
                            copy::ONION_SKIN,
                            if onion_on { copy::OFF } else { copy::ON }
                        );
                        cx.notify();
                    })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    design::button(
                        "anim-play",
                        play_label,
                        if playing {
                            design::ButtonKind::Secondary
                        } else {
                            design::ButtonKind::Primary
                        },
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.anim_playing = !this.anim_playing;
                        if this.anim_playing {
                            this.anim_tick = 0;
                            this.reset_anim_clock();
                            this.shell.status = copy::PREVIEW_PLAYING.into();
                        } else {
                            this.shell.status = copy::PREVIEW_STOPPED.into();
                        }
                        cx.notify();
                    })),
                )
                .child(hint(copy::PREVIEW_TIMING)),
        );
    if playing {
        block = block.child(animation_preview(view));
    }
    block
}
