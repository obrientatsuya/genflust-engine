//! Mapeamento de teclas do winit para nomes canônicos usados por
//! `engine.toml [input]` e pelos bindings `input.*`.

use winit::keyboard::{Key, NamedKey};

pub(crate) fn key_name(key: &Key) -> Option<String> {
    match key {
        Key::Character(text) => Some(text.to_lowercase()),
        Key::Named(named) => Some(
            match named {
                NamedKey::ArrowLeft => "left",
                NamedKey::ArrowRight => "right",
                NamedKey::ArrowUp => "up",
                NamedKey::ArrowDown => "down",
                NamedKey::Space => "space",
                NamedKey::Enter => "enter",
                NamedKey::Escape => "escape",
                NamedKey::Tab => "tab",
                NamedKey::Backspace => "backspace",
                NamedKey::Delete => "delete",
                NamedKey::Shift => "shift",
                NamedKey::Control => "control",
                NamedKey::Alt => "alt",
                _ => return None,
            }
            .to_string(),
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::key_name;
    use winit::keyboard::{Key, NamedKey};

    #[test]
    fn maps_common_keys_to_canonical_names() {
        assert_eq!(key_name(&Key::Character("A".into())).as_deref(), Some("a"));
        assert_eq!(
            key_name(&Key::Named(NamedKey::ArrowLeft)).as_deref(),
            Some("left")
        );
        assert_eq!(
            key_name(&Key::Named(NamedKey::Space)).as_deref(),
            Some("space")
        );
        assert_eq!(
            key_name(&Key::Named(NamedKey::Escape)).as_deref(),
            Some("escape")
        );
        assert_eq!(key_name(&Key::Dead(None)), None);
    }
}
