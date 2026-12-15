//! Tokens e componentes visuais compartilhados por TODAS as interfaces GPUI
//! (ENG-08 / RCD): superfícies escuras neutras e densas inspiradas em Linear
//! (chrome, listas, badges, ação primária óbvia) e Zed (painéis/editor
//! utilitário, preview, tipografia compacta). Decisões guiadas por RCD:
//! hierarquia de atenção (ação primária com contraste), números precisos,
//! estados vazios com próxima ação e uma linguagem semântica única.
use gpui::{Div, FontWeight, ParentElement, Stateful, Styled, div, prelude::*, px, rgb};

pub const BG: u32 = 0x0D0D10;
pub const PANEL: u32 = 0x131317;
pub const SURFACE: u32 = 0x18181D;
pub const ELEVATED: u32 = 0x22222A;
pub const BORDER: u32 = 0x282832;
pub const BORDER_STRONG: u32 = 0x393946;
pub const TEXT: u32 = 0xE7E7EC;
pub const TEXT_MUTED: u32 = 0x9C9CAB;
pub const TEXT_FAINT: u32 = 0x6F6F80;
pub const ACCENT: u32 = 0x6E79F2;
pub const ACCENT_TEXT: u32 = 0xFFFFFF;
pub const OK: u32 = 0x3FB950;
pub const ERR: u32 = 0xF85149;
pub const WARN: u32 = 0xD29922;
pub const INFO: u32 = 0x58A6FF;
pub const PURPLE: u32 = 0xA371F7;

pub const SIDEBAR_W: f32 = 236.0;
pub const INSPECTOR_W: f32 = 292.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
}

/// Botão com contraste guiado: a ação primária é a única com preenchimento
/// accent; secundária usa superfície + borda; ghost não compete.
pub fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<String>,
    kind: ButtonKind,
) -> Stateful<Div> {
    let (bg, fg, border) = match kind {
        ButtonKind::Primary => (ACCENT, ACCENT_TEXT, ACCENT),
        ButtonKind::Secondary => (ELEVATED, TEXT, BORDER_STRONG),
        ButtonKind::Ghost => (PANEL, TEXT_MUTED, BORDER),
    };
    div()
        .id(id.into())
        .px_2()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .text_sm()
        .font_weight(if kind == ButtonKind::Primary {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        })
        .child(label.into())
}

pub fn badge(label: impl Into<String>, color: u32) -> Div {
    div()
        .px_1()
        .py_1()
        .rounded_sm()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(color))
        .text_color(rgb(color))
        .text_xs()
        .child(label.into())
}

pub fn section_header(title: impl Into<String>, meta: Option<String>) -> Div {
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(TEXT_FAINT))
                .child(title.into().to_uppercase()),
        );
    if let Some(meta) = meta {
        row = row.child(div().text_xs().text_color(rgb(TEXT_FAINT)).child(meta));
    }
    row
}

pub fn panel_card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_md()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
}

pub fn kpi(label: impl Into<String>, value: impl Into<String>, color: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .px_2()
        .py_1()
        .rounded_md()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_xs()
                .text_color(rgb(TEXT_FAINT))
                .child(label.into()),
        )
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(color))
                .child(value.into()),
        )
}

/// Estado vazio que sempre diz o que fazer agora (RCD: nunca tela morta).
pub fn empty_state(title: impl Into<String>, next_action: impl Into<String>) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .p_4()
        .w_full()
        .rounded_md()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(TEXT))
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child(next_action.into()),
        )
}

pub fn field_row(label: impl Into<String>, value: impl Into<String>, color: u32) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .px_2()
        .py_1()
        .rounded_md()
        .bg(rgb(SURFACE))
        .child(
            div()
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child(label.into()),
        )
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(color))
                .child(value.into()),
        )
}

pub fn divider() -> Div {
    div().h(px(1.)).w_full().bg(rgb(BORDER))
}
