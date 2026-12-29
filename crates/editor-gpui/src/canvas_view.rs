//! Pixel-perfect canvas: zoom 1..64, pan, grid overlay, unit-scale preview.
use editor_core::preview_1x;
use gpui::{
    App, Bounds, Context, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement,
    Pixels, Point, ScrollDelta, ScrollWheelEvent, Styled, Window, canvas, div, prelude::*, px, rgb,
};

use super::{canvas_fit, canvas_paint, design, view::EditorView};

impl EditorView {
    fn canvas_point(&self, position: Point<Pixels>) -> (f64, f64) {
        let (origin_x, origin_y) = self.canvas_origin.get();
        (
            f64::from(f32::from(position.x) - origin_x),
            f64::from(f32::from(position.y) - origin_y),
        )
    }

    fn canvas_moved(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let (x, y) = self.canvas_point(event.position);
        if let Some((last_x, last_y)) = self.pan_drag {
            if event.pressed_button == Some(MouseButton::Middle) {
                self.shell.pan_canvas(x - last_x, y - last_y);
                self.pan_drag = Some((x, y));
            } else {
                self.pan_drag = None;
            }
        } else if event.pressed_button == Some(MouseButton::Left)
            && let Some((px, py)) = self.shell.canvas.pixel_at(x, y)
        {
            self.shell.pointer_move(px as i32, py as i32);
        }
        self.shell.set_canvas_cursor(x, y);
        cx.notify();
    }

    fn canvas_scrolled(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        // Wheel over the canvas is zoom only; never let the outer scroll
        // container scroll the workspace page at the same time.
        cx.stop_propagation();
        let delta = match event.delta {
            ScrollDelta::Pixels(p) => f32::from(p.y),
            ScrollDelta::Lines(p) => p.y,
        };
        if delta == 0.0 {
            return;
        }
        let (x, y) = self.canvas_point(event.position);
        let zoom = self.shell.canvas.zoom;
        let next = if delta > 0.0 {
            zoom.saturating_mul(2)
        } else {
            zoom.div_ceil(2).max(1)
        };
        self.shell.zoom_canvas_at(next, x, y);
        cx.notify();
    }

    pub(super) fn canvas_area(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let doc = &self.shell.document;
        let canvas_state = &self.shell.canvas;
        let viewport_w = canvas_state.viewport_w;
        let viewport_h = canvas_state.viewport_h;
        let width = doc.width;
        let height = doc.height;
        let pixels = doc.pixels.clone();
        let palette = doc.palette.clone();
        let colors: Vec<u32> = (0..palette.colors.len())
            .map(|index| {
                let c = palette.rgba(index as u8);
                (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b)
            })
            .collect();
        let zoom = canvas_state.zoom;
        let pan_x = canvas_state.pan_x;
        let pan_y = canvas_state.pan_y;
        let grid = canvas_state.grid;
        let visible = canvas_state.visible_bounds();
        let origin_cell = self.canvas_origin.clone();
        let surface_colors = colors.clone();
        let onion: Vec<(i32, Vec<u8>)> = self
            .shell
            .session
            .onion_layers()
            .into_iter()
            .map(|layer| (layer.offset, layer.pixels))
            .collect();

        let surface = canvas(
            move |bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App| {
                origin_cell.set((f32::from(bounds.origin.x), f32::from(bounds.origin.y)));
            },
            move |bounds, (), window: &mut Window, _cx: &mut App| {
                let frame = canvas_paint::Frame {
                    width,
                    height,
                    pixels: &pixels,
                    colors: &surface_colors,
                    zoom,
                    pan_x,
                    pan_y,
                    grid,
                    visible,
                    viewport_w,
                    viewport_h,
                    onion: &onion,
                };
                canvas_paint::paint(window, bounds, &frame);
            },
        )
        .w(px(viewport_w as f32))
        .h(px(viewport_h as f32))
        .flex_shrink_0();

        let preview = preview_1x(doc);
        let preview_w = preview.width;
        let preview_h = preview.height;
        let preview_pixels = preview.pixels;
        let preview_colors = colors;
        let preview_surface = canvas(
            |_: Bounds<Pixels>, _window: &mut Window, _cx: &mut App| {},
            move |bounds, (), window: &mut Window, _cx: &mut App| {
                canvas_fit::paint_preview(
                    window,
                    bounds,
                    preview_w,
                    preview_h,
                    &preview_pixels,
                    &preview_colors,
                    design::PANEL,
                );
            },
        )
        .w(px(preview_w.max(1) as f32))
        .h(px(preview_h.max(1) as f32))
        .flex_shrink_0();

        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .w_full()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .gap_3()
                    .child(
                        div()
                            .text_xs()
                            .font_family(design::font_mono())
                            .text_color(rgb(design::TEXT_MUTED))
                            .truncate()
                            .child(self.shell.canvas.status_label()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(design::font_mono())
                                    .text_color(rgb(design::TEXT_FAINT))
                                    .child(design::keycap(crate::design_copy::SCALE_ONE)),
                            )
                            .child(
                                div()
                                    .overflow_hidden()
                                    .border_1()
                                    .border_color(rgb(design::BORDER_STRONG))
                                    .bg(rgb(design::PANEL))
                                    .p(px(2.))
                                    .child(preview_surface),
                            ),
                    ),
            )
            .child(
                div()
                    .id("canvas-viewport")
                    .w(px(viewport_w as f32))
                    .h(px(viewport_h as f32))
                    .overflow_hidden()
                    .flex_shrink_0()
                    .border_1()
                    .border_color(rgb(design::BORDER_STRONG))
                    .on_mouse_move(cx.listener(|this: &mut EditorView, event, _, cx| {
                        this.canvas_moved(event, cx);
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this: &mut EditorView, event: &MouseDownEvent, _, cx| {
                            this.text_focus = None;
                            let (x, y) = this.canvas_point(event.position);
                            if let Some((px, py)) = this.shell.canvas.pixel_at(x, y)
                                && let Err(err) = this.shell.pointer_down(px as i32, py as i32)
                            {
                                this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                            }
                            cx.notify();
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this: &mut EditorView, _, _, cx| {
                            if let Err(err) = this.shell.pointer_up() {
                                this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                            }
                            cx.notify();
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Middle,
                        cx.listener(|this: &mut EditorView, event: &MouseDownEvent, _, _| {
                            this.pan_drag = Some(this.canvas_point(event.position));
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Middle,
                        cx.listener(|this: &mut EditorView, _, _, cx| {
                            this.pan_drag = None;
                            cx.notify();
                        }),
                    )
                    .on_scroll_wheel(cx.listener(|this: &mut EditorView, event, _, cx| {
                        this.canvas_scrolled(event, cx);
                    }))
                    .child(surface),
            )
    }
}
