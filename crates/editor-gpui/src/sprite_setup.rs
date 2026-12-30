//! New sprite / import / project resolution workbench panel and quick guide.

use gpui::{Context, Div, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
pub(super) use super::sprite_guide::guide_panel;
use super::sprite_setup_controls::{
    DimAxis, dim_row, frame_stepper, preset_button, project_row, resolution_preset,
};
use super::sprite_widgets::{hint, label, text_field};
use super::view::{EditorView, TextField};
use crate::design_copy as copy;

pub(super) fn panel(view: &EditorView, cx: &mut Context<EditorView>) -> Div {
    let focus = view.text_focus;
    let name = text_field(
        ("setup-name", 1),
        &view.new_name,
        "sprite_name",
        focus == Some(TextField::NewName),
        128.,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        this.focus_text(TextField::NewName, cx);
    }));
    let new_card = div()
        .flex()
        .flex_col()
        .gap_2()
        .w(px(270.))
        .p_3()
        .border_1()
        .border_color(rgb(design::BORDER))
        .bg(rgb(design::SURFACE))
        .child(design::section_header(copy::NEW_SPRITE, None))
        .child(label(copy::NAME_HINT))
        .child(name)
        .child(label(format!(
            "{}: {}{}",
            copy::WIDTH,
            view.new_width,
            copy::PX
        )))
        .child(dim_row(view, cx, "width", view.new_width, DimAxis::Width))
        .child(label(format!(
            "{}: {}{}",
            copy::HEIGHT,
            view.new_height,
            copy::PX
        )))
        .child(dim_row(
            view,
            cx,
            "height",
            view.new_height,
            DimAxis::Height,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .gap_1()
                .child(preset_button("16x16", 16, 16, cx))
                .child(preset_button("32x32", 32, 32, cx))
                .child(preset_button("64x64", 64, 64, cx)),
        )
        .child(label(format!("{}: {}", copy::FRAMES, view.new_frames)))
        .child(frame_stepper(
            "new-frames",
            view.new_frames,
            |v| v.new_frames,
            |v, n| v.new_frames = n,
            cx,
        ))
        .child(
            design::icon_button(
                "setup-create",
                design::Icon::QuillInk,
                copy::CREATE_SPRITE,
                design::ButtonKind::Primary,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.create_sprite_from_panel(cx);
            })),
        );

    let import_path = text_field(
        ("setup-path", 2),
        &view.import_path,
        copy::PLACEHOLDER_IMPORT,
        focus == Some(TextField::ImportPath),
        238.,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        this.focus_text(TextField::ImportPath, cx);
    }));
    let import_card = div()
        .flex()
        .flex_col()
        .gap_2()
        .w(px(270.))
        .p_3()
        .border_1()
        .border_color(rgb(design::BORDER))
        .bg(rgb(design::SURFACE))
        .child(design::section_header(copy::IMPORT_PSD, None))
        .child(label(copy::FILE_PATH))
        .child(import_path)
        .child(label(format!(
            "{}: {}",
            copy::SPLIT_FRAMES,
            view.import_frames
        )))
        .child(frame_stepper(
            "import-frames",
            view.import_frames,
            |v| v.import_frames,
            |v, n| v.import_frames = n,
            cx,
        ))
        .child(hint(copy::IMPORT_FORMATS))
        .child(
            design::icon_button(
                "setup-import",
                design::Icon::MetalGate,
                copy::IMPORT_FILE,
                design::ButtonKind::Secondary,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.import_from_panel(cx);
            })),
        );

    let project_card = div()
        .flex()
        .flex_col()
        .gap_2()
        .w(px(250.))
        .p_3()
        .border_1()
        .border_color(rgb(design::BORDER))
        .bg(rgb(design::SURFACE))
        .child(design::section_header(copy::PROJECT_RES, None))
        .child(label(format!(
            "{}: {}{}",
            copy::WIDTH,
            view.project_w,
            copy::PX
        )))
        .child(project_row(view, cx, true))
        .child(label(format!(
            "{}: {}{}",
            copy::HEIGHT,
            view.project_h,
            copy::PX
        )))
        .child(project_row(view, cx, false))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .child(resolution_preset("320x180", 320, 180, cx))
                .child(resolution_preset("480x270", 480, 270, cx))
                .child(resolution_preset("640x360", 640, 360, cx)),
        )
        .child(
            design::button(
                "setup-res",
                copy::APPLY_RESOLUTION,
                design::ButtonKind::Secondary,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.apply_project_resolution(cx);
            })),
        );

    design::panel_card()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(design::section_header(
                    copy::WORKBENCH,
                    Some(copy::WORKBENCH_META.into()),
                ))
                .child(
                    design::button("setup-close", copy::CLOSE, design::ButtonKind::Ghost).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.setup_open = false;
                            this.text_focus = None;
                            cx.notify();
                        }),
                    ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_3()
                .items_start()
                .child(new_card)
                .child(import_card)
                .child(project_card),
        )
}
