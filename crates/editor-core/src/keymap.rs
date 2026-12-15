//! Atalhos de navegação do canvas (ENG-07-02-S04): convenções familiares e
//! remapeamento mínimo, com conflito explícito (E152).

use std::collections::BTreeMap;

use api::EngineError;

use crate::canvas::CanvasAction;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanvasKeymap {
    bindings: BTreeMap<CanvasAction, String>,
}

impl Default for CanvasKeymap {
    fn default() -> Self {
        let mut bindings = BTreeMap::new();
        for (action, key) in [
            (CanvasAction::ZoomIn, "="),
            (CanvasAction::ZoomOut, "-"),
            (CanvasAction::ZoomReset, "0"),
            (CanvasAction::ZoomFit, "f"),
            (CanvasAction::ToggleGrid, "g"),
            (CanvasAction::PanLeft, "left"),
            (CanvasAction::PanRight, "right"),
            (CanvasAction::PanUp, "up"),
            (CanvasAction::PanDown, "down"),
        ] {
            bindings.insert(action, key.to_string());
        }
        Self { bindings }
    }
}

impl CanvasKeymap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn key(&self, action: CanvasAction) -> &str {
        self.bindings.get(&action).map(String::as_str).unwrap_or("")
    }

    pub fn lookup(&self, key: &str) -> Option<CanvasAction> {
        let key = normalize_key(key);
        self.bindings
            .iter()
            .find(|(_, bound)| bound.as_str() == key)
            .map(|(action, _)| *action)
    }

    /// Remapeamento mínimo: uma tecla por ação; conflito é E152 (nunca
    /// sobrescreve silenciosamente outro atalho).
    pub fn rebind(&mut self, action: CanvasAction, key: &str) -> Result<(), EngineError> {
        let key = normalize_key(key);
        if key.is_empty() || key.contains(' ') {
            return Err(EngineError::new(
                "E152",
                "invalid canvas shortcut",
                "use a key without space, e.g. g, f, left, ctrl-z",
            ));
        }
        if let Some((other, _)) = self
            .bindings
            .iter()
            .find(|(bound, value)| **bound != action && value.as_str() == key)
        {
            return Err(EngineError::new(
                "E152",
                format!("shortcut '{key}' already belongs to {}", other.label()),
                "pick another key or remove the conflicting shortcut",
            ));
        }
        self.bindings.insert(action, key);
        Ok(())
    }

    pub fn bindings(&self) -> Vec<(CanvasAction, &str)> {
        CanvasAction::all()
            .into_iter()
            .map(|action| (action, self.key(action)))
            .collect()
    }
}

fn normalize_key(key: &str) -> String {
    let key = key.trim().to_lowercase();
    match key.as_str() {
        "+" | "plus" => "=".into(),
        other => other.into(),
    }
}
