//! One editable scene field in the Live View inspector.
use editor_core::SceneFieldView;
use gpui::{
    Context, IntoElement, MouseButton, MouseDownEvent, ParentElement, Styled, div, prelude::*, px,
    rgb,
};

use super::design;
use super::live_view::LiveView;

pub(super) fn field_control(
    key: &str,
    comp: &str,
    field: &SceneFieldView,
    id: usize,
    cx: &mut Context<LiveView>,
) -> impl IntoElement {
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_1()
        .w_full()
        .py_1()
        .child(
            div()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(design::TEXT_MUTED))
                .child(field.name.clone()),
        );
    if !field.numeric {
        return row.child(
            div()
                .text_xs()
                .font_family(design::font_mono())
                .text_color(rgb(design::TEXT))
                .child(field.value.clone()),
        );
    }
    let value = field.value.clone();
    let key_drag = key.to_string();
    let comp_drag = comp.to_string();
    let field_drag = field.name.clone();
    let value_drag = value.clone();
    let key_minus = key.to_string();
    let comp_minus = comp.to_string();
    let field_minus = field.name.clone();
    let value_minus = value.clone();
    let key_plus = key.to_string();
    let comp_plus = comp.to_string();
    let field_plus = field.name.clone();
    let value_plus = value.clone();
    row = row.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_1()
            .child(
                design::button(
                    (gpui::SharedString::from(format!("fminus-{id}")), id),
                    "-",
                    design::ButtonKind::Ghost,
                )
                .on_click(cx.listener(move |this: &mut LiveView, _, _, cx| {
                    this.step_field(
                        &key_minus,
                        &comp_minus,
                        &field_minus,
                        &value_minus,
                        -1.0,
                        cx,
                    );
                })),
            )
            .child(
                div()
                    .id(("fdrag", id))
                    .px_1()
                    .min_w(px(48.))
                    .text_center()
                    .text_xs()
                    .font_family(design::font_mono())
                    .text_color(rgb(design::TEXT))
                    .border_b_1()
                    .border_color(rgb(design::BORDER))
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(design::TEXT)))
                    .child(value)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this: &mut LiveView, event: &MouseDownEvent, _, cx| {
                            let x = f32::from(event.position.x);
                            this.start_numeric_drag(
                                &key_drag,
                                &comp_drag,
                                &field_drag,
                                &value_drag,
                                x,
                                cx,
                            );
                        }),
                    ),
            )
            .child(
                design::button(
                    (gpui::SharedString::from(format!("fplus-{id}")), id),
                    "+",
                    design::ButtonKind::Ghost,
                )
                .on_click(cx.listener(move |this: &mut LiveView, _, _, cx| {
                    this.step_field(&key_plus, &comp_plus, &field_plus, &value_plus, 1.0, cx);
                })),
            ),
    );
    row
}
