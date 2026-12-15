//! Setup panel controls (size/project steppers, create/import actions, guide).
use std::path::PathBuf;

use gpui::{
    Context, Div, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px, rgb,
};

use super::design;
use super::view::EditorView;

#[derive(Clone, Copy)]
pub(super) enum DimAxis {
    Width,
    Height,
}

pub(super) fn dim_row(
    _view: &EditorView,
    cx: &mut Context<EditorView>,
    prefix: &'static str,
    _current: u32,
    axis: DimAxis,
) -> Div {
    let mut row = div().flex().flex_row().items_center().gap_1();
    for delta in [-8i32, -1] {
        row = row.child(
            design::button(
                (
                    SharedString::from(format!("dim-{prefix}-minus")),
                    delta.unsigned_abs() as usize,
                ),
                format!("{delta}"),
                design::ButtonKind::Ghost,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let value = match axis {
                    DimAxis::Width => &mut this.new_width,
                    DimAxis::Height => &mut this.new_height,
                };
                *value = (*value as i32 + delta).clamp(1, 4096) as u32;
                cx.notify();
            })),
        );
    }
    for delta in [1i32, 8] {
        row = row.child(
            design::button(
                (
                    SharedString::from(format!("dim-{prefix}-plus")),
                    delta as usize,
                ),
                format!("+{delta}"),
                design::ButtonKind::Ghost,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let value = match axis {
                    DimAxis::Width => &mut this.new_width,
                    DimAxis::Height => &mut this.new_height,
                };
                *value = (*value as i32 + delta).clamp(1, 4096) as u32;
                cx.notify();
            })),
        );
    }
    row
}

pub(super) fn preset_button(
    label: &'static str,
    width: u32,
    height: u32,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    design::button(
        ("dim-preset", width as usize),
        label,
        design::ButtonKind::Ghost,
    )
    .on_click(cx.listener(move |this, _, _, cx| {
        this.new_width = width;
        this.new_height = height;
        cx.notify();
    }))
}

pub(super) fn resolution_preset(
    label: &'static str,
    width: u32,
    height: u32,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    design::button(
        ("res-preset", (width + height) as usize),
        label,
        design::ButtonKind::Ghost,
    )
    .on_click(cx.listener(move |this, _, _, cx| {
        this.project_w = width;
        this.project_h = height;
        cx.notify();
    }))
}

pub(super) fn project_row(
    view: &EditorView,
    cx: &mut Context<EditorView>,
    width_axis: bool,
) -> Div {
    let value = if width_axis {
        view.project_w
    } else {
        view.project_h
    };
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .child(
            design::button(
                (SharedString::from("res-minus"), usize::from(width_axis)),
                "-16",
                design::ButtonKind::Ghost,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let slot = if width_axis {
                    &mut this.project_w
                } else {
                    &mut this.project_h
                };
                *slot = (*slot as i32 - 16).clamp(8, 4096) as u32;
                cx.notify();
            })),
        )
        .child(
            div()
                .w(px(40.))
                .text_center()
                .font_family(design::font_mono())
                .text_sm()
                .child(value.to_string()),
        )
        .child(
            design::button(
                (SharedString::from("res-plus"), usize::from(width_axis)),
                "+16",
                design::ButtonKind::Ghost,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let slot = if width_axis {
                    &mut this.project_w
                } else {
                    &mut this.project_h
                };
                *slot = (*slot as i32 + 16).clamp(8, 4096) as u32;
                cx.notify();
            })),
        )
}

pub(super) fn frame_stepper(
    prefix: &'static str,
    current: u32,
    get: fn(&EditorView) -> u32,
    set: fn(&mut EditorView, u32),
    cx: &mut Context<EditorView>,
) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .child(
            design::button(
                (SharedString::from(format!("{prefix}-minus")), 0usize),
                "-",
                design::ButtonKind::Ghost,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let next = get(this).saturating_sub(1).max(1);
                set(this, next);
                cx.notify();
            })),
        )
        .child(
            div()
                .w(px(32.))
                .text_center()
                .font_family(design::font_mono())
                .text_sm()
                .child(current.to_string()),
        )
        .child(
            design::button(
                (SharedString::from(format!("{prefix}-plus")), 1usize),
                "+",
                design::ButtonKind::Ghost,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let next = get(this).saturating_add(1).clamp(1, 256);
                set(this, next);
                cx.notify();
            })),
        )
}

impl EditorView {
    pub(super) fn create_sprite_from_panel(&mut self, cx: &mut Context<Self>) {
        self.text_focus = None;
        match self.shell.new_sprite(
            self.new_name.trim(),
            self.new_width,
            self.new_height,
            self.new_frames,
        ) {
            Ok(()) => {
                self.setup_open = false;
                self.anim_playing = false;
                self.anim_index = None;
                self.reset_anim_clock();
            }
            Err(err) => {
                self.shell.last_error = Some(format!("{}: {} | {}", err.code, err.msg, err.fix));
            }
        }
        cx.notify();
    }

    pub(super) fn import_from_panel(&mut self, cx: &mut Context<Self>) {
        self.text_focus = None;
        if self.import_path.trim().is_empty() {
            self.shell.last_error = Some(
                "E170: no import file | drag a .psd/.png onto the window or type its path".into(),
            );
            cx.notify();
            return;
        }
        let path = PathBuf::from(self.import_path.trim());
        match self
            .shell
            .import_sprite(self.new_name.trim(), &path, self.import_frames)
        {
            Ok(_) => {
                self.setup_open = false;
                self.anim_playing = false;
                self.anim_index = None;
                self.reset_anim_clock();
            }
            Err(err) => {
                self.shell.last_error = Some(format!("{}: {} | {}", err.code, err.msg, err.fix));
            }
        }
        cx.notify();
    }

    pub(super) fn apply_project_resolution(&mut self, cx: &mut Context<Self>) {
        if let Err(err) = self
            .shell
            .set_project_resolution(self.project_w, self.project_h)
        {
            self.shell.last_error = Some(format!("{}: {} | {}", err.code, err.msg, err.fix));
        }
        cx.notify();
    }
}

pub(super) fn guide_panel() -> Div {
    let line = |text: &str| {
        div()
            .text_xs()
            .text_color(rgb(design::TEXT_MUTED))
            .child(text.to_string())
    };
    design::panel_card()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap_1()
        .child(design::section_header("Quick guide", None))
        .child(line("1. Draw: pick a color in Palette, choose a tool, draw on the canvas. Wheel zooms, middle-drag pans."))
        .child(line("2. Frames: add/duplicate frames, click a thumbnail to edit it, set hold ticks; Onion skin shows neighbors."))
        .child(line("3. Animation: add a named animation, adjust fps/loop, press Play preview to watch it with runtime timing."))
        .child(line("4. Colors: click a swatch, type #rrggbb and Apply, or + Add color (up to 255). Save writes palette.txt."))
        .child(line("5. Assets: New / Import creates a blank sprite or imports PSD/PNG (drop files on the window). Ctrl+S saves."))
}
