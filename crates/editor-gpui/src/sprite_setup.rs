//! New sprite / import / project resolution workbench panel and quick guide.

use gpui::{Context, Div, ParentElement, Styled, div, prelude::*, px, rgb};

use super::design;
pub(super) use super::sprite_setup_controls::guide_panel;
use super::sprite_setup_controls::{
    DimAxis, dim_row, frame_stepper, preset_button, project_row, resolution_preset,
};
use super::sprite_widgets::{hint, label, text_field};
use super::view::{EditorView, TextField};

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
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(design::BORDER))
        .bg(rgb(design::SURFACE))
        .child(design::section_header("New sprite", None))
        .child(label("Name (lower_snake_case)"))
        .child(name)
        .child(label(format!("Width: {}px", view.new_width)))
        .child(dim_row(view, cx, "width", view.new_width, DimAxis::Width))
        .child(label(format!("Height: {}px", view.new_height)))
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
        .child(label(format!("Frames: {}", view.new_frames)))
        .child(frame_stepper(
            "new-frames",
            view.new_frames,
            |v| v.new_frames,
            |v, n| v.new_frames = n,
            cx,
        ))
        .child(hint("Creates assets/<name>.png + sidecar TOML."))
        .child(
            design::button("setup-create", "Create sprite", design::ButtonKind::Primary).on_click(
                cx.listener(|this, _, _, cx| {
                    this.create_sprite_from_panel(cx);
                }),
            ),
        );

    let import_path = text_field(
        ("setup-path", 2),
        &view.import_path,
        "type path or drop .psd/.png here",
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
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(design::BORDER))
        .bg(rgb(design::SURFACE))
        .child(design::section_header("Import PSD / PNG", None))
        .child(label("File path (or drag a file onto the window)"))
        .child(import_path)
        .child(label(format!(
            "Split horizontally into frames: {}",
            view.import_frames
        )))
        .child(frame_stepper(
            "import-frames",
            view.import_frames,
            |v| v.import_frames,
            |v, n| v.import_frames = n,
            cx,
        ))
        .child(hint(
            "PSD merged composite (8-bit RGB/RGBA/Grayscale) or PNG. New colors are added to the palette up to 255.",
        ))
        .child(hint("Uses the Name above; choose a fresh name before importing."))
        .child(
            design::button("setup-import", "Import file", design::ButtonKind::Secondary)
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
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(design::BORDER))
        .bg(rgb(design::SURFACE))
        .child(design::section_header("Project resolution", None))
        .child(label(format!("Width: {}px", view.project_w)))
        .child(project_row(view, cx, true))
        .child(label(format!("Height: {}px", view.project_h)))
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
        .child(hint(
            "Written as resolution = [w, h] in engine.toml; game and Live View use it on the next run.",
        ))
        .child(
            design::button("setup-res", "Apply resolution", design::ButtonKind::Secondary)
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
                    "Workbench setup",
                    Some("create · import · project".into()),
                ))
                .child(
                    design::button("setup-close", "Close", design::ButtonKind::Ghost).on_click(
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
