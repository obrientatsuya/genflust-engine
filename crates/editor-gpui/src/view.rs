//! Painéis do shell: Workspace (lateral), Asset (documento/pixels/metadados)
//! e Commands/status (ações + diagnósticos). Renderização declarativa GPUI.

use editor_core::{Panel, ShellAction, ShellState};
use gpui::{
    Context, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px,
    rgb,
};

pub struct EditorView {
    shell: ShellState,
}

impl EditorView {
    pub fn new(shell: ShellState) -> Self {
        Self { shell }
    }

    fn run_action(&mut self, action: ShellAction) {
        if let Err(err) = self.shell.apply(action) {
            self.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
        }
    }

    fn header(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .border_1()
            .border_color(rgb(0x313244))
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .child(self.shell.title()),
            )
            .child(div().text_sm().text_color(rgb(0x9399b2)).child(format!(
                "rev {} · {}",
                self.shell.document.revision,
                self.shell.document.png_path.display()
            )))
    }

    fn workspace_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div()
            .flex()
            .flex_col()
            .w(px(260.))
            .h_full()
            .p_3()
            .gap_2()
            .bg(rgb(0x181825))
            .border_1()
            .border_color(rgb(0x313244))
            .text_sm()
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0x89b4fa))
                    .child("Workspace"),
            );
        for (index, name) in self.shell.workspace.sprites.iter().enumerate() {
            let name_for_click = name.clone();
            let selected = name == &self.shell.document.name;
            panel = panel.child(
                div()
                    .id(("sprite", index))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if selected {
                        rgb(0x313244)
                    } else {
                        rgb(0x181825)
                    })
                    .text_color(if selected {
                        rgb(0xf9e2af)
                    } else {
                        rgb(0xcdd6f4)
                    })
                    .on_click(cx.listener(move |this: &mut Self, _, _, cx| {
                        if let Err(err) = this.shell.open_asset(&name_for_click) {
                            this.shell.last_error = Some(format!("{}: {}", err.code, err.msg));
                        }
                        cx.notify();
                    }))
                    .child(format!("spr  {name}")),
            );
        }
        if self.shell.workspace.sprites.is_empty() {
            panel = panel.child(
                div()
                    .text_color(rgb(0x6c7086))
                    .child("(sem sprites em assets/)"),
            );
        }
        let files = self.shell.workspace.files.iter().take(24).map(|file| {
            div()
                .text_xs()
                .text_color(rgb(0x9399b2))
                .child(file.clone())
        });
        panel.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .pt_2()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0x89b4fa))
                        .child("Projeto"),
                )
                .children(files),
        )
    }

    fn asset_panel(&self) -> impl IntoElement {
        let doc = &self.shell.document;
        let palette = doc.palette.clone();
        let max_dim = doc.width.max(doc.height).max(1);
        let scale = (480 / max_dim).clamp(2, 12) as f32;
        let grid = (0..doc.height).map(|y| {
            let row = (0..doc.width).map(|x| {
                let index = doc
                    .pixels
                    .get((y * doc.width + x) as usize)
                    .copied()
                    .unwrap_or(0);
                let c = palette.rgba(index.min(31));
                let color = (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b);
                div().w(px(scale)).h(px(scale)).bg(rgb(color))
            });
            div().flex().flex_row().children(row)
        });
        let meta = &doc.meta;
        let pivot = meta
            .pivot
            .map(|p| format!("{},{}", p[0], p[1]))
            .unwrap_or_else(|| "-".into());
        let hitbox = meta
            .hitbox
            .map(|h| format!("{},{},{},{}", h[0], h[1], h[2], h[3]))
            .unwrap_or_else(|| "-".into());
        let animations = meta
            .animations
            .iter()
            .map(|a| format!("{}:{}-{}@{}", a.name, a.from, a.to, a.fps))
            .collect::<Vec<_>>()
            .join(", ");
        div()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .p_4()
            .gap_3()
            .bg(rgb(0x11111b))
            .text_color(rgb(0xcdd6f4))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_lg()
                            .child(format!("Asset — {}", doc.name)),
                    )
                    .child(format!(
                        "{}x{} · sidecar: {}",
                        doc.width,
                        doc.height,
                        doc.sidecar_path.display()
                    ))
                    .child(format!(
                        "frames {} · fps {} · tags {}",
                        meta.frames,
                        meta.fps,
                        if meta.tags.is_empty() {
                            "-".into()
                        } else {
                            meta.tags.join(",")
                        }
                    ))
                    .child(format!(
                        "pivô {pivot} · hitbox {hitbox} · animações {}",
                        if animations.is_empty() {
                            "-".into()
                        } else {
                            animations
                        }
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(rgb(0x313244))
                    .rounded_md()
                    .p_2()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x9399b2))
                            .child("Preview indexado (paleta do projeto)"),
                    )
                    .children(grid),
            )
    }

    fn status_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = ShellAction::all().into_iter().map(|action| {
            div()
                .id(action.label())
                .px_3()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .bg(rgb(0x313244))
                .text_color(rgb(0xcdd6f4))
                .on_click(cx.listener(move |this: &mut Self, _, _, cx| {
                    this.run_action(action);
                    cx.notify();
                }))
                .child(action.label())
        });
        let diag = if let Some(err) = &self.shell.last_error {
            div().text_color(rgb(0xf38ba8)).child(err.clone())
        } else if let Some(first) = self.shell.diagnostics.first() {
            div().text_color(rgb(0xf9e2af)).child(format!(
                "{} ({} diagnóstico(s))",
                first,
                self.shell.diagnostics.len()
            ))
        } else {
            div()
                .text_color(rgb(0xa6e3a1))
                .child(self.shell.status.clone())
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
            .gap_3()
            .bg(rgb(0x1e1e2e))
            .border_1()
            .border_color(rgb(0x313244))
            .text_sm()
            .child(diag)
            .child(div().flex().flex_row().gap_2().children(buttons))
    }
}

impl Render for EditorView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = self.shell.panel;
        let _ = Panel::Asset;
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x11111b))
            .text_color(rgb(0xcdd6f4))
            .child(self.header())
            .child(
                div()
                    .id("main-scroll")
                    .flex()
                    .flex_row()
                    .flex_1()
                    .overflow_y_scroll()
                    .child(self.workspace_panel(cx))
                    .child(self.asset_panel()),
            )
            .child(self.status_panel(cx))
    }
}
