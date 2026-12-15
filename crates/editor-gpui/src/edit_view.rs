//! Editing toolbar: flat tool chips and current color (palette lives in the
//! right inspector so 255 colors stay usable).
use editor_core::{ShellState, Tool};
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb};

pub(super) use super::edit_frames::layers_panel;

use super::design;
use super::sprite_widgets::session_colors;
use super::view::EditorView;

pub(super) fn edit_toolbar(shell: &ShellState, cx: &mut Context<EditorView>) -> impl IntoElement {
    let tools = Tool::all().into_iter().map(|tool| {
        let selected = shell.session.tool == tool;
        div()
            .id(("tool-btn", tool as usize))
            .px_2()
            .py_1()
            .rounded(px(5.))
            .cursor_pointer()
            .bg(rgb(if selected {
                design::ACCENT
            } else {
                design::SURFACE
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
                design::ACCENT
            } else {
                design::BORDER
            }))
            .text_xs()
            .on_click(cx.listener(move |this: &mut EditorView, _, _, cx| {
                this.text_focus = None;
                this.shell.set_tool(tool);
                cx.notify();
            }))
            .child(tool.label())
    });
    let colors = session_colors(&shell.session);
    let selected = (shell.session.color as usize).min(colors.len().saturating_sub(1));
    let current = colors.get(selected).copied().unwrap_or(0);
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_1()
                .children(tools),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .w(px(16.))
                        .h(px(16.))
                        .rounded(px(3.))
                        .border_1()
                        .border_color(rgb(design::BORDER_STRONG))
                        .bg(rgb(current)),
                )
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_MUTED))
                        .child(format!("Current color {:02}", selected)),
                )
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_FAINT))
                        .child(format!(
                            "{} colors in palette (edit in Palette)",
                            colors.len()
                        )),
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
