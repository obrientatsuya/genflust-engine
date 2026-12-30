//! Sprite editor palette section: swatch grid, hex editor, add color.
use gpui::{Context, Div, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
use super::sprite_widgets::{label, session_colors, text_field};
use super::view::{EditorView, TextField};
use crate::design_copy as copy;

pub(super) fn section(view: &EditorView, cx: &mut Context<EditorView>) -> Div {
    let session = &view.shell.session;
    let palette_len = session.doc.palette.colors.len();
    let selected = (session.color as usize).min(palette_len.saturating_sub(1));
    let swatches = (0..palette_len).map(|index| {
        let c = &session.doc.palette.colors[index];
        let color = (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b);
        let is_selected = index == selected;
        div()
            .id(("pal-swatch", index))
            .w(px(16.))
            .h(px(16.))
            .cursor_pointer()
            .bg(rgb(color))
            .border_1()
            .border_color(rgb(if is_selected {
                design::TEXT
            } else {
                design::BORDER_STRONG
            }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.text_focus = None;
                this.shell.set_color(index as u8);
                this.shell.status = format!(
                    "{} {:02} {} #{:02X}{:02X}{:02X}",
                    copy::COLOR,
                    index,
                    copy::SELECTED,
                    this.shell.session.doc.palette.colors[index].r,
                    this.shell.session.doc.palette.colors[index].g,
                    this.shell.session.doc.palette.colors[index].b
                );
                cx.notify();
            }))
    });
    let selected_hex = view
        .shell
        .session
        .doc
        .palette
        .colors
        .get(selected)
        .map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
        .unwrap_or_else(|| "#000000".into());
    let hex_focused = view.text_focus == Some(TextField::ColorHex);
    let hex_value = if hex_focused {
        view.color_hex.as_str()
    } else {
        selected_hex.as_str()
    };
    let hex_field = text_field(
        ("pal-hex", selected),
        hex_value,
        "#rrggbb",
        hex_focused,
        86.,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        this.focus_text(TextField::ColorHex, cx);
    }));

    div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .child(design::section_header(
            crate::design_copy::PALETTE,
            Some(format!("{palette_len} / 255")),
        ))
        .child(
            div()
                .id("palette-grid")
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .max_h(px(132.))
                .overflow_y_scroll()
                .children(swatches),
        )
        .child(label(format!("{}: {:02}", copy::SELECTED_COLOR, selected)))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .w(px(22.))
                        .h(px(22.))
                        .border_1()
                        .border_color(rgb(design::BORDER_STRONG))
                        .bg(rgb(selected_color_u32(view))),
                )
                .child(hex_field)
                .child(
                    design::button("pal-apply", "Apply", design::ButtonKind::Secondary).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.apply_hex_color(cx);
                        }),
                    ),
                )
                .child(
                    design::button("pal-add", copy::ADD_COLOR, design::ButtonKind::Ghost).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.add_new_color(cx);
                        }),
                    ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .child(design::keycap("#rrggbb"))
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_FAINT))
                        .child("palette.txt"),
                ),
        )
}

fn selected_color_u32(view: &EditorView) -> u32 {
    let session = &view.shell.session;
    let index = (session.color as usize).min(session.doc.palette.colors.len().saturating_sub(1));
    session_colors(session).get(index).copied().unwrap_or(0)
}

pub(super) fn current_color_hex(shell: &editor_core::ShellState) -> String {
    let session = &shell.session;
    let index = (session.color as usize).min(session.doc.palette.colors.len().saturating_sub(1));
    session
        .doc
        .palette
        .colors
        .get(index)
        .map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
        .unwrap_or_else(|| "#000000".into())
}

impl EditorView {
    pub(super) fn apply_hex_color(&mut self, cx: &mut Context<Self>) {
        let raw = self.color_hex.trim().trim_start_matches('#');
        if raw.len() != 6 || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
            self.shell.last_error = Some(copy::ERR_INVALID_COLOR.into());
            cx.notify();
            return;
        }
        let parse =
            |range: std::ops::Range<usize>| u8::from_str_radix(&raw[range], 16).unwrap_or(0);
        let (r, g, b) = (parse(0..2), parse(2..4), parse(4..6));
        let index = (self.shell.session.color as usize).min(
            self.shell
                .session
                .doc
                .palette
                .colors
                .len()
                .saturating_sub(1),
        );
        if let Err(err) = self.shell.edit_color_rgb(index, r, g, b) {
            self.shell.last_error = Some(format!("{}: {} | {}", err.code, err.msg, err.fix));
        }
        self.text_focus = None;
        cx.notify();
    }

    pub(super) fn add_new_color(&mut self, cx: &mut Context<Self>) {
        let len = self.shell.session.doc.palette.colors.len();
        let mut candidate = (128u8, 128u8, 128u8);
        for n in ((len as u32).max(32) + 1..).take(2000) {
            let c = (
                ((n * 67 + 40) % 256) as u8,
                ((n * 131 + 90) % 256) as u8,
                ((n * 197 + 160) % 256) as u8,
            );
            let exists = self
                .shell
                .session
                .doc
                .palette
                .colors
                .iter()
                .any(|p| p.r == c.0 && p.g == c.1 && p.b == c.2);
            if !exists {
                candidate = c;
                break;
            }
        }
        match self
            .shell
            .add_palette_color_rgb(candidate.0, candidate.1, candidate.2)
        {
            Ok(index) => {
                self.shell.set_color(index);
                self.text_focus = None;
            }
            Err(err) => {
                self.shell.last_error = Some(format!("{}: {} | {}", err.code, err.msg, err.fix));
            }
        }
        cx.notify();
    }
}
