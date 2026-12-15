//! Live View input and state application (actions, scene refresh, transport).
use std::time::Instant;

use editor_core::SceneDoc;
use gpui::{Context, KeyDownEvent, KeyUpEvent, MouseButton, MouseMoveEvent};
use live::agent::AgentAction;

use super::live_view::{LiveView, normalize_key, overlay_at, preferred_entity};

impl LiveView {
    pub(super) fn apply_actions(&mut self, actions: Vec<AgentAction>) {
        for action in actions {
            if is_scene_action(&action.kind) {
                self.scene_dirty = true;
            }
            match action.kind.as_str() {
                "select" | "component_add" | "prop_change" | "entity_add" | "window_click"
                    if !action.target.is_empty() && self.entity_exists(&action.target) =>
                {
                    self.selected_entity = Some(action.target.clone());
                }
                "window_click" => {
                    if let (Some(x), Some(y)) = (action.x, action.y)
                        && (action.window.is_empty() || action.window == "game")
                    {
                        self.click_mark = Some((x, y));
                        self.click_age = 0;
                        if action.target.is_empty()
                            && let Some(hit) = overlay_at(&self.frame, x as f32, y as f32)
                        {
                            self.selected_entity = Some(hit);
                        }
                    }
                }
                _ => {}
            }
            self.actions.push(action);
        }
        if self.actions.len() > 240 {
            let drop = self.actions.len() - 240;
            self.actions.drain(0..drop);
        }
        if !self.actions.is_empty() {
            self.selected_action = Some(self.actions.len() - 1);
        }
    }

    pub(super) fn entity_exists(&self, key: &str) -> bool {
        self.scene
            .as_ref()
            .is_some_and(|s| s.entities().iter().any(|e| e.key == key))
    }

    /// Re-read the active scene TOML; returns true when the editable view changed.
    pub(super) fn refresh_scene_from_disk(&mut self) -> bool {
        if self.drag_numeric.is_some() {
            return false;
        }
        let fresh = SceneDoc::open(&self.root).ok().flatten();
        let differs = match (&self.scene, &fresh) {
            (Some(a), Some(b)) => {
                a.rel_path() != b.rel_path()
                    || a.scene_name() != b.scene_name()
                    || a.entities() != b.entities()
            }
            (None, None) => false,
            _ => true,
        };
        if differs {
            self.scene = fresh;
            self.ensure_selection();
            true
        } else {
            if self.selected_entity.is_none() {
                self.selected_entity = self.scene.as_ref().and_then(preferred_entity);
            }
            false
        }
    }

    pub(super) fn ensure_selection(&mut self) {
        let keys: Vec<String> = self
            .scene
            .as_ref()
            .map(|s| s.entities().into_iter().map(|e| e.key).collect())
            .unwrap_or_default();
        if let Some(sel) = &self.selected_entity {
            if !keys.contains(sel) {
                self.selected_entity = keys.first().cloned();
            }
        } else if let Some(key) = self.scene.as_ref().and_then(preferred_entity) {
            self.selected_entity = Some(key);
        }
    }

    pub(super) fn toggle_pause(&mut self, cx: &mut Context<Self>) {
        self.paused = !self.paused;
        self.clock.reset();
        self.last_timer = Instant::now();
        self.status = Some((
            false,
            if self.paused {
                "Paused".into()
            } else {
                "Running".into()
            },
        ));
        cx.notify();
    }

    pub(super) fn step(&mut self, cx: &mut Context<Self>) {
        self.paused = true;
        self.clock.reset();
        self.last_timer = Instant::now();
        self.backend.tick(16);
        let actions = self.backend.drain_actions();
        if !actions.is_empty() {
            self.apply_actions(actions);
        }
        self.frame = self.backend.frame();
        cx.notify();
    }

    pub(super) fn restart(&mut self, cx: &mut Context<Self>) {
        self.paused = false;
        self.keys_down.clear();
        self.clock.reset();
        self.last_timer = Instant::now();
        self.backend.restart();
        self.frame = self.backend.frame();
        self.status = Some((false, "Restarted".into()));
        cx.notify();
    }

    pub(super) fn on_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let raw = event.keystroke.key.to_lowercase();
        if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
            return;
        }
        if raw == "p" && !event.is_held {
            self.toggle_pause(cx);
            return;
        }
        if raw == "." || raw == "period" {
            self.step(cx);
            return;
        }
        let key = normalize_key(&raw);
        if !self.keys_down.contains(&key) {
            self.keys_down.push(key.clone());
            self.backend.queue_input(&key, true);
        }
    }

    pub(super) fn on_key_up(&mut self, event: &KeyUpEvent) {
        let raw = event.keystroke.key.to_lowercase();
        let key = normalize_key(&raw);
        self.keys_down.retain(|k| k != &key);
        self.backend.queue_input(&key, false);
    }

    pub(super) fn on_mouse_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if let Some(drag) = self.drag_numeric.clone() {
            if event.pressed_button == Some(MouseButton::Left) {
                self.update_numeric_drag(&drag, event.position, cx);
            } else {
                self.finish_numeric_drag(cx);
            }
        }
    }
}

fn is_scene_action(kind: &str) -> bool {
    matches!(
        kind,
        "prop_change"
            | "component_add"
            | "component_remove"
            | "entity_add"
            | "entity_remove"
            | "scene_change"
    )
}
