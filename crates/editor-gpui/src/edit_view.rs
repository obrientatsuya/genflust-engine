//! Editing controls: tool chips, palette swatches, layers and frames.
use super::design;
use super::view::EditorView;
use editor_core::{ShellState, Tool};
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

pub(super) fn edit_toolbar(shell: &ShellState, cx: &mut Context<EditorView>) -> impl IntoElement {
    let tools = Tool::all().into_iter().map(|tool| {
        let selected = shell.session.tool == tool;
        div()
            .id(("tool-btn", tool as usize))
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .bg(rgb(if selected {
                design::ACCENT
            } else {
                design::ELEVATED
            }))
            .hover(|style| {
                style.bg(rgb(if selected {
                    design::ACCENT_HOVER
                } else {
                    design::HOVER
                }))
            })
            .text_color(rgb(if selected {
                design::ACCENT_TEXT
            } else {
                design::TEXT_MUTED
            }))
            .border_1()
            .border_color(rgb(if selected {
                design::ACCENT_HOVER
            } else {
                design::BORDER
            }))
            .text_xs()
            .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                this.shell.set_tool(tool);
                cx.notify();
            }))
            .child(tool.label())
    });
    let colors = (0..32usize).map(|index| {
        let c = shell.session.doc.palette.colors[index];
        let selected = shell.session.color as usize == index;
        let color = (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b);
        div()
            .id(("color-swatch", index))
            .w(px(17.))
            .h(px(17.))
            .rounded_sm()
            .cursor_pointer()
            .bg(rgb(color))
            .border_1()
            .border_color(rgb(if selected {
                design::TEXT
            } else {
                design::BORDER_STRONG
            }))
            .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                this.shell.set_color(index as u8);
                cx.notify();
            }))
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().flex().flex_row().flex_wrap().gap_1().children(tools))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(design::TEXT_FAINT))
                        .child(format!("COLOR {}", shell.session.color)),
                )
                .children(colors),
        )
}

pub(super) fn layers_and_frames(
    shell: &ShellState,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let layers = (0..shell.session.layer_count()).map(|index| {
        let layer = &shell.session.layers[index];
        let selected = shell.session.active_layer == index;
        let name = layer.name.clone();
        let visible = layer.visible;
        div()
            .id(("layer-row", index))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_2()
            .w_full()
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .bg(rgb(if selected {
                design::ELEVATED
            } else {
                design::SURFACE
            }))
            .border_1()
            .border_color(rgb(if selected {
                design::CYAN
            } else {
                design::BORDER
            }))
            .hover(|style| style.bg(rgb(design::HOVER)))
            .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                let _ = this.shell.session.set_active_layer(index);
                this.shell.sync_from_session();
                cx.notify();
            }))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(if selected {
                        design::TEXT
                    } else {
                        design::TEXT_MUTED
                    }))
                    .child(format!(
                        "{} {name}{}",
                        if selected { "▸" } else { " " },
                        if visible { "" } else { " (hidden)" }
                    )),
            )
            .child(
                design::button(
                    ("layer-vis", index),
                    if visible { "hide" } else { "show" },
                    design::ButtonKind::Ghost,
                )
                .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                    let _ = this.shell.session.set_layer_visible(index, !visible);
                    this.shell.sync_from_session();
                    cx.notify();
                })),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(design::section_header(
                    "Layers",
                    Some(format!("{}", shell.session.layer_count())),
                ))
                .child(
                    design::button("add-layer", "+ layer", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this: &mut EditorView, _, _, cx| {
                            let name = format!("layer_{}", this.shell.session.layer_count() + 1);
                            if let Err(err) = this.shell.session.add_layer(&name) {
                                this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                            }
                            this.shell.sync_from_session();
                            cx.notify();
                        }),
                    ),
                ),
        )
        .child(div().flex().flex_col().gap_1().children(layers))
        .child(design::section_header(
            "Frames",
            Some(format!(
                "{} / {}",
                shell.session.active_frame + 1,
                shell.session.frame_count()
            )),
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(
                    design::button("frame-prev", "<", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this: &mut EditorView, _, _, cx| {
                            let cur = this.shell.session.active_frame;
                            if cur > 0 {
                                let _ = this.shell.session.set_active_frame(cur - 1);
                                this.shell.sync_from_session();
                            }
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    design::button("frame-next", ">", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this: &mut EditorView, _, _, cx| {
                            let cur = this.shell.session.active_frame;
                            if cur + 1 < this.shell.session.frame_count() {
                                let _ = this.shell.session.set_active_frame(cur + 1);
                                this.shell.sync_from_session();
                            }
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    design::button("add-frame", "+", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this: &mut EditorView, _, _, cx| {
                            let _ = this.shell.session.add_frame();
                            this.shell.sync_from_session();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    design::button("dup-frame", "dup", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this: &mut EditorView, _, _, cx| {
                            let cur = this.shell.session.active_frame;
                            let _ = this.shell.session.duplicate_frame(cur);
                            this.shell.sync_from_session();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    design::button("rm-frame", "rem", design::ButtonKind::Ghost).on_click(
                        cx.listener(|this: &mut EditorView, _, _, cx| {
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
}
fn tool_for_key(key: &str) -> Option<Tool> {
    match key {
        "b" => Some(Tool::Pencil),
        "e" => Some(Tool::Eraser),
        "i" => Some(Tool::Eyedropper),
        "l" => Some(Tool::Line),
        "r" => Some(Tool::Rect),
        "o" => Some(Tool::Ellipse),
        "u" => Some(Tool::Bucket),
        "c" => Some(Tool::Select),
        "v" => Some(Tool::Move),
        _ => None,
    }
}
pub(super) fn handle_edit_key(
    shell: &mut ShellState,
    key: &str,
    control: bool,
    shift: bool,
) -> bool {
    if control && key == "s" {
        let _ = shell.save();
        return true;
    }
    if control && key == "z" {
        if shift {
            shell.redo();
        } else {
            shell.undo();
        }
        return true;
    }
    if control && key == "y" {
        shell.redo();
        return true;
    }
    if key == "escape" {
        shell.cancel_gesture();
        return true;
    }
    if let Some(tool) = tool_for_key(key) {
        shell.set_tool(tool);
        return true;
    }
    false
}
