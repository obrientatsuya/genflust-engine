//! Sprite editor text fields, drag-drop import prefill and animation clock.
use std::path::PathBuf;
use std::time::Instant;

use gpui::{Context, KeyDownEvent};

use super::sprite_palette;
use super::view::{EditorView, TextField};

impl EditorView {
    pub(super) fn reset_anim_clock(&mut self) {
        self.clock.reset();
        self.last_timer = Instant::now();
    }

    pub(super) fn on_anim_timer(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let elapsed_ms = now.duration_since(self.last_timer).as_secs_f64() * 1000.0;
        self.last_timer = now;
        if !self.anim_playing {
            self.clock.reset();
            return;
        }
        let steps = self.clock.advance(elapsed_ms);
        if steps == 0 {
            return;
        }
        self.anim_tick = self.anim_tick.wrapping_add(u64::from(steps));
        cx.notify();
    }

    pub(super) fn focus_text(&mut self, field: TextField, cx: &mut Context<Self>) {
        if field == TextField::ColorHex {
            self.color_hex = sprite_palette::current_color_hex(&self.shell);
        }
        if field == TextField::ImportPath {
            self.setup_open = true;
        }
        self.text_focus = Some(field);
        cx.notify();
    }

    pub(super) fn text_buffer_mut(&mut self, field: TextField) -> &mut String {
        match field {
            TextField::NewName => &mut self.new_name,
            TextField::ImportPath => &mut self.import_path,
            TextField::AnimName => &mut self.anim_name,
            TextField::ColorHex => &mut self.color_hex,
        }
    }

    pub(super) fn handle_text_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let key = event.keystroke.key.to_lowercase();
        let control = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;
        if control && key == "s" {
            let _ = self.shell.save();
            cx.notify();
            return true;
        }
        if control {
            return false;
        }
        if key == "escape" {
            self.text_focus = None;
            cx.notify();
            return true;
        }
        if key == "enter" {
            if self.text_focus == Some(TextField::ColorHex) {
                self.apply_hex_color(cx);
            } else {
                self.text_focus = None;
                cx.notify();
            }
            return true;
        }
        if key == "backspace" {
            if let Some(field) = self.text_focus {
                self.text_buffer_mut(field).pop();
            }
            cx.notify();
            return true;
        }
        let typed = event
            .keystroke
            .key_char
            .clone()
            .or_else(|| (key == "space").then(|| " ".to_string()))
            .or_else(|| (key.chars().count() == 1).then(|| key.clone()));
        let Some(typed) = typed else {
            return true;
        };
        let Some(ch) = typed.chars().next() else {
            return true;
        };
        let Some(field) = self.text_focus else {
            return false;
        };
        if ch.is_control() {
            return true;
        }
        let accepted = match field {
            TextField::ColorHex => {
                (ch.is_ascii_hexdigit() || ch == '#') && self.color_hex.len() < 7
            }
            TextField::NewName | TextField::AnimName => {
                (ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
                    && self.text_buffer_mut(field).len() < 40
            }
            TextField::ImportPath => self.import_path.len() < 300,
        };
        if accepted {
            let push_ch = match field {
                TextField::NewName | TextField::AnimName => ch.to_ascii_lowercase(),
                _ => ch,
            };
            self.text_buffer_mut(field).push(push_ch);
        }
        cx.notify();
        true
    }

    pub(super) fn accept_drop(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let Some(path) = paths.iter().find(|p| {
            matches!(
                p.extension()
                    .and_then(|e| e.to_str())
                    .map(str::to_ascii_lowercase)
                    .as_deref(),
                Some("psd" | "png")
            )
        }) else {
            self.shell.last_error = Some(
                "E170: dropped file must be .psd or .png | export 8-bit PSD/PNG and drop again"
                    .into(),
            );
            cx.notify();
            return;
        };
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("imported");
        let mut clean = String::new();
        for ch in stem.chars() {
            let lower = ch.to_ascii_lowercase();
            if lower.is_ascii_lowercase() || lower.is_ascii_digit() || lower == '_' || lower == '-'
            {
                clean.push(lower);
            } else if !clean.ends_with('_') {
                clean.push('_');
            }
        }
        let clean = clean.trim_matches('_').to_string();
        let clean = if clean.is_empty() {
            "imported".to_string()
        } else if clean.starts_with(|c: char| c.is_ascii_digit()) {
            format!("s_{clean}")
        } else {
            clean
        };
        self.import_path = path.display().to_string();
        self.new_name = clean;
        self.setup_open = true;
        self.text_focus = None;
        self.shell.status = format!(
            "file ready to import: {} | adjust name/frames and click Import",
            path.display()
        );
        self.shell.last_error = None;
        cx.notify();
    }
}
