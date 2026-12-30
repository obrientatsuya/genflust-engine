//! Inspector relations: spatial parent/socket/policy preview, logical kit
//! references and declared message routes.
use editor_core::{LOGICAL_SLOTS, SceneEntityView};
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, rgb};

use super::design;
use super::scene_inspector::tiny;
use super::scene_view::SceneView;
use crate::design_copy as copy;
pub(super) fn relations_section(
    view: &SceneView,
    entity: &SceneEntityView,
    entities: &[SceneEntityView],
    cx: &mut Context<SceneView>,
) -> impl IntoElement {
    let key = entity.key.clone();
    let parent = entity.parent.clone();
    let socket = entity.socket.clone();
    let align = entity.attach_align;
    let policy = entity
        .remove_policy
        .clone()
        .unwrap_or_else(|| "detach".into());
    let mut candidates: Vec<Option<String>> = vec![None];
    for other in entities {
        if other.key != key {
            candidates.push(Some(other.key.clone()));
        }
    }
    let next_parent = next_in_cycle(&candidates, parent.as_ref());
    let sockets: Vec<String> = parent
        .as_deref()
        .and_then(|p| entities.iter().find(|e| e.key == p))
        .map(|p| p.sockets.clone())
        .unwrap_or_default();
    let mut socket_opts: Vec<Option<String>> = vec![None];
    socket_opts.extend(sockets.into_iter().map(Some));
    let next_socket = next_in_cycle(&socket_opts, socket.as_ref());
    let next_policy = if policy == "destroy" {
        "detach"
    } else {
        "destroy"
    };
    let removal = view.doc.preview_removal(&key);
    let display = format!(
        "{} {} | {} {} | {}",
        copy::PARENT,
        parent.as_deref().unwrap_or("-"),
        copy::SOCKET,
        socket.as_deref().unwrap_or("-"),
        policy
    );
    let (k1, np) = (key.clone(), next_parent);
    let (k2, p2, ns, pol2) = (
        key.clone(),
        parent.clone(),
        next_socket.clone(),
        parent.is_some().then(|| policy.clone()),
    );
    let (k3, p3, s3, pol3) = (
        key.clone(),
        parent.clone(),
        socket.clone(),
        parent.is_some().then(|| policy.clone()),
    );
    let (k4, p4, s4) = (key.clone(), parent.clone(), socket.clone());
    let k5 = key.clone();
    let mut section = div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .child(design::section_header(copy::SPATIAL_RELATION, None))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .flex_wrap()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_MUTED))
                        .child(display),
                )
                .child(tiny("scene-parent-cycle", "parent").on_click(cx.listener(
                    move |this: &mut SceneView, _, _, cx| {
                        let result = this.doc.set_parent(&k1, np.as_deref(), None, false, None);
                        this.set_result(result);
                        cx.notify();
                    },
                )))
                .child(tiny("scene-socket-cycle", "socket").on_click(cx.listener(
                    move |this: &mut SceneView, _, _, cx| {
                        let result = this.doc.set_parent(
                            &k2,
                            p2.as_deref(),
                            ns.as_deref(),
                            align,
                            pol2.as_deref(),
                        );
                        this.set_result(result);
                        cx.notify();
                    },
                )))
                .child(tiny("scene-align-cycle", "align").on_click(cx.listener(
                    move |this: &mut SceneView, _, _, cx| {
                        let result = this.doc.set_parent(
                            &k3,
                            p3.as_deref(),
                            s3.as_deref(),
                            !align,
                            pol3.as_deref(),
                        );
                        this.set_result(result);
                        cx.notify();
                    },
                )))
                .child(tiny("scene-policy-cycle", "policy").on_click(cx.listener(
                    move |this: &mut SceneView, _, _, cx| {
                        let result = this.doc.set_parent(
                            &k4,
                            p4.as_deref(),
                            s4.as_deref(),
                            align,
                            Some(next_policy),
                        );
                        this.set_result(result);
                        cx.notify();
                    },
                )))
                .child(tiny("scene-detach", "detach").on_click(cx.listener(
                    move |this: &mut SceneView, _, _, cx| {
                        let result = this.doc.detach(&k5);
                        this.set_result(result);
                        cx.notify();
                    },
                ))),
        );
    for line in removal {
        section = section.child(
            div()
                .text_xs()
                .text_color(rgb(design::TEXT_FAINT))
                .child(format!("{}: {line}", copy::IF_REMOVED)),
        );
    }
    section
}
fn next_in_cycle(options: &[Option<String>], current: Option<&String>) -> Option<String> {
    let idx = options
        .iter()
        .position(|candidate| candidate.as_deref() == current.map(String::as_str))
        .map(|i| (i + 1) % options.len())
        .unwrap_or(0);
    options.get(idx).cloned().flatten()
}

pub(super) fn references_section(
    _view: &SceneView,
    entity: &SceneEntityView,
    entities: &[SceneEntityView],
    cx: &mut Context<SceneView>,
) -> impl IntoElement {
    let key = entity.key.clone();
    let mut section = div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .child(design::section_header(copy::LOGICAL_REFS, None));
    for (idx, slot) in LOGICAL_SLOTS.iter().enumerate() {
        let slot = *slot;
        let current = entity.references.get(slot).cloned();
        let mut options: Vec<Option<String>> = vec![None];
        for other in entities {
            if other.key != entity.key {
                options.push(Some(other.key.clone()));
            }
        }
        let next = next_in_cycle(&options, current.as_ref());
        let key = key.clone();
        section = section.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .w_full()
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_MUTED))
                        .child(format!("{slot}: {}", current.as_deref().unwrap_or("-"))),
                )
                .child(
                    tiny(("scene-ref-cycle", idx), "cycle").on_click(cx.listener(
                        move |this: &mut SceneView, _, _, cx| {
                            let result = this.doc.set_reference(&key, slot, next.as_deref());
                            this.set_result(result);
                            cx.notify();
                        },
                    )),
                ),
        );
    }
    section
}

pub(super) fn messages_section(
    _view: &SceneView,
    entity: &SceneEntityView,
    entities: &[SceneEntityView],
    cx: &mut Context<SceneView>,
) -> impl IntoElement {
    let key = entity.key.clone();
    let key_add = key.clone();
    let other = entities
        .iter()
        .find(|e| e.key != entity.key)
        .map(|e| e.key.clone());
    let mut section = div().flex().flex_col().gap_1().w_full().child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .child(design::section_header(
                "Messages",
                Some(format!("{}", entity.messages.len())),
            ))
            .child(tiny("scene-msg-add", "+").on_click(cx.listener(
                move |this: &mut SceneView, _, _, cx| {
                    let Some(target) = other.clone() else {
                        this.status = (true, copy::ADD_ENTITY_FIRST.into());
                        cx.notify();
                        return;
                    };
                    let result = this.doc.add_message(
                        &key_add,
                        "ping",
                        &target,
                        std::collections::BTreeMap::new(),
                    );
                    this.set_result(result);
                    cx.notify();
                },
            ))),
    );
    for (idx, message) in entity.messages.iter().enumerate() {
        let key = key.clone();
        section = section.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .w_full()
                .child(
                    div()
                        .text_xs()
                        .font_family(design::font_mono())
                        .text_color(rgb(design::TEXT_MUTED))
                        .truncate()
                        .child(format!("{} -> {}", message.name, message.target)),
                )
                .child(tiny(("scene-msg-rm", idx), "rm").on_click(cx.listener(
                    move |this: &mut SceneView, _, _, cx| {
                        let result = this.doc.remove_message(&key, idx);
                        this.set_result(result);
                        cx.notify();
                    },
                ))),
        );
    }
    section
}
