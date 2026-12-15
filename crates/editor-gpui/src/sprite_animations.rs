//! Named animation ranges and playback selection for the sprite inspector.
use editor_core::LoopMode;
use gpui::{Context, Div, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::sprite_widgets::{hint, text_field};
use super::view::{EditorView, TextField};

pub(super) fn animations_block(view: &EditorView, cx: &mut Context<EditorView>) -> Div {
    let session = &view.shell.session;
    let animations: Vec<(String, u32, u32, u32, LoopMode)> = session
        .doc
        .meta
        .animations
        .iter()
        .map(|a| (a.name.clone(), a.from, a.to, a.fps, a.mode))
        .collect();
    let selected = view.anim_index;
    let frames = session.frame_count() as u32;
    let mut rows = Vec::new();
    let all_selected = selected.is_none();
    rows.push(
        div()
            .id("anim-all")
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .px_1()
            .py_1()
            .rounded(px(4.))
            .cursor_pointer()
            .bg(rgb(if all_selected {
                design::ELEVATED
            } else {
                design::PANEL
            }))
            .on_click(cx.listener(|this, _, _, cx| {
                this.anim_index = None;
                this.anim_tick = 0;
                this.reset_anim_clock();
                cx.notify();
            }))
            .child(div().text_xs().child("All frames (default)"))
            .child(
                div()
                    .text_xs()
                    .font_family(design::font_mono())
                    .text_color(rgb(design::TEXT_FAINT))
                    .child(format!("F1-F{frames} @{}fps", session.doc.meta.fps.max(1))),
            ),
    );
    for (idx, (name, from, to, fps, mode)) in animations.iter().enumerate() {
        let (name_c, name_fps, name_fps2, name_mode, name_rm) = (
            name.clone(),
            name.clone(),
            name.clone(),
            name.clone(),
            name.clone(),
        );
        let (from_c, to_c, fps_c, mode_c) = (*from, *to, *fps, *mode);
        let is_sel = selected == Some(idx);
        let next_mode = match mode {
            LoopMode::Forward => LoopMode::PingPong,
            LoopMode::PingPong => LoopMode::Once,
            LoopMode::Once => LoopMode::Forward,
        };
        rows.push(
            div()
                .id(("anim-row", idx))
                .flex()
                .flex_col()
                .gap_1()
                .w_full()
                .px_1()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(if is_sel {
                    design::ELEVATED
                } else {
                    design::PANEL
                }))
                .child(
                    div()
                        .id(("anim-name", idx))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.anim_index = Some(idx);
                            this.anim_tick = 0;
                            this.reset_anim_clock();
                            this.shell.status = format!("animation selected: {}", name_c);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .font_family(design::font_mono())
                                .text_color(rgb(design::TEXT))
                                .child(name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_family(design::font_mono())
                                .text_color(rgb(design::TEXT_MUTED))
                                .child(format!(
                                    "F{}-F{} {} @{fps}fps {}",
                                    from + 1,
                                    to + 1,
                                    match mode {
                                        LoopMode::Forward => "fwd",
                                        LoopMode::PingPong => "ping",
                                        LoopMode::Once => "once",
                                    },
                                    match mode {
                                        LoopMode::Forward => "forward",
                                        LoopMode::PingPong => "ping_pong",
                                        LoopMode::Once => "once",
                                    }
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_1()
                        .child(
                            design::button(
                                ("anim-fps-minus", idx),
                                "-fps",
                                design::ButtonKind::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    let next = fps_c.saturating_sub(1).max(1);
                                    if let Err(err) = this
                                        .shell
                                        .session
                                        .set_animation(&name_fps, from_c, to_c, next, mode_c)
                                    {
                                        this.shell.last_error =
                                            Some(format!("{}: {}", err.code, err.msg));
                                    }
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            design::button(
                                ("anim-fps-plus", idx),
                                "+fps",
                                design::ButtonKind::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if let Err(err) = this.shell.session.set_animation(
                                        &name_fps2,
                                        from_c,
                                        to_c,
                                        fps_c.saturating_add(1),
                                        mode_c,
                                    ) {
                                        this.shell.last_error =
                                            Some(format!("{}: {}", err.code, err.msg));
                                    }
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            design::button(
                                ("anim-mode", idx),
                                format!("loop: {}", mode.label()),
                                design::ButtonKind::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if let Err(err) = this
                                        .shell
                                        .session
                                        .set_animation(&name_mode, from_c, to_c, fps_c, next_mode)
                                    {
                                        this.shell.last_error =
                                            Some(format!("{}: {}", err.code, err.msg));
                                    }
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            design::button(("anim-rm", idx), "x", design::ButtonKind::Ghost)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(err) = this.shell.session.remove_animation(&name_rm)
                                    {
                                        this.shell.last_error =
                                            Some(format!("{}: {}", err.code, err.msg));
                                    }
                                    this.anim_index = None;
                                    cx.notify();
                                })),
                        ),
                ),
        );
    }
    let field = text_field(
        ("anim-field", 0),
        &view.anim_name,
        "animation_name",
        view.text_focus == Some(TextField::AnimName),
        118.,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        this.focus_text(TextField::AnimName, cx);
    }));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .child(design::section_header(
            "Animations",
            Some(format!("{} named", animations.len())),
        ))
        .child(hint(
            "Named ranges saved in the sidecar for gfx.anim; click one to preview it.",
        ))
        .child(div().flex().flex_col().gap_1().children(rows))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .child(field)
                .child(
                    design::button("anim-add", "+ Add animation", design::ButtonKind::Secondary)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.text_focus = None;
                            let raw = this.anim_name.trim().to_string();
                            let name = if raw.is_empty() {
                                format!("anim_{}", this.shell.session.doc.meta.animations.len() + 1)
                            } else {
                                raw
                            };
                            match this.shell.session.set_animation(
                                &name,
                                0,
                                frames.saturating_sub(1),
                                8,
                                LoopMode::Forward,
                            ) {
                                Ok(()) => {
                                    let idx = this
                                        .shell
                                        .session
                                        .doc
                                        .meta
                                        .animations
                                        .iter()
                                        .position(|a| a.name == name);
                                    this.anim_index = idx;
                                    this.anim_name.clear();
                                    this.anim_tick = 0;
                                    this.shell.status =
                                        format!("animation added: {name} (all frames @8fps)");
                                    this.shell.last_error = None;
                                }
                                Err(err) => {
                                    this.shell.last_error =
                                        Some(format!("{}: {} | {}", err.code, err.msg, err.fix));
                                }
                            }
                            cx.notify();
                        })),
                ),
        )
}
