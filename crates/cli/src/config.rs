//! `engine.toml` (ENGINE_VISION2 §2.2: projeto mínimo). Fase 1: nome,
//! paleta e cena opcionais.

use std::collections::BTreeMap;
use std::path::Path;

use api::EngineError;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct EngineConfig {
    pub name: String,
    /// Paleta de 32 cores em texto (`i hex` por linha). Opcional.
    pub palette: Option<String>,
    /// Cena TOML (`schema = 1`). Sem cena = cena implícita (só main.luau).
    pub scene: Option<String>,
    /// Capacidades exigidas pelo projeto (ENG-01-05-S03). Precisam existir no
    /// build; indisponível = erro com correção, nunca silêncio (R18).
    #[serde(default)]
    pub features: Vec<String>,
    /// Ações de input: nome (`lower_snake_case`) → teclas físicas.
    /// `input.down("jump")` resolve a ação; teclas cruas continuam válidas.
    #[serde(default)]
    pub input: BTreeMap<String, Vec<String>>,
}

/// Capacidades previstas pelo doc (§3.3); nomes fora disso são erro.
pub const KNOWN_FEATURES: &[&str] = &[
    "window",
    "audio",
    "physics",
    "animation",
    "tilemap",
    "juice",
    "mcp",
    "live",
    "editor",
];

/// Capacidades compiladas nesta distribuição (fase 1: nenhuma opcional).
pub const AVAILABLE_FEATURES: &[&str] = &[];

impl EngineConfig {
    /// Valida as capacidades declaradas contra o build atual.
    pub fn validate_features(&self) -> Result<(), EngineError> {
        for f in &self.features {
            if !KNOWN_FEATURES.contains(&f.as_str()) {
                return Err(EngineError::new(
                    "E024",
                    format!("capacidade desconhecida: {f}"),
                    format!("use uma de: {}", KNOWN_FEATURES.join(", ")),
                )
                .at("engine.toml", 0));
            }
            if !AVAILABLE_FEATURES.contains(&f.as_str()) {
                return Err(EngineError::new(
                    "E025",
                    format!("capacidade indisponível nesta distribuição: {f}"),
                    format!("remova \"{f}\" de features ou rode um build com a feature {f}"),
                )
                .at("engine.toml", 0));
            }
        }
        Ok(())
    }
}

impl EngineConfig {
    pub fn load(root: &Path) -> Result<Self, EngineError> {
        let path = root.join("engine.toml");
        let text = std::fs::read_to_string(&path).map_err(|e| {
            EngineError::new(
                "E020",
                format!("não consegui ler {}: {e}", path.display()),
                "rode engine new <nome> ou crie engine.toml com name = \"...\"",
            )
        })?;
        let cfg: EngineConfig = toml::from_str(&text).map_err(|e| {
            EngineError::new(
                "E021",
                format!("engine.toml inválido: {e}"),
                "confira o schema: name = \"...\", palette/scene opcionais",
            )
        })?;
        if cfg.name.trim().is_empty() {
            return Err(EngineError::new(
                "E022",
                "engine.toml sem name",
                "adicione name = \"nome-do-projeto\"",
            ));
        }
        validate_input(&cfg.input)?;
        Ok(cfg)
    }
}

/// Ações de input: nome `lower_snake_case` e ao menos uma tecla não vazia.
fn validate_input(input: &BTreeMap<String, Vec<String>>) -> Result<(), EngineError> {
    for (action, keys) in input {
        if !is_action_name(action) {
            return Err(EngineError::new(
                "E028",
                format!("ação de input inválida: {action}"),
                "use lower_snake_case (a-z, 0-9, _) começando com letra",
            )
            .at("engine.toml", 0));
        }
        if keys.is_empty() {
            return Err(EngineError::new(
                "E028",
                format!("ação de input sem teclas: {action}"),
                "declare ao menos uma tecla, ex.: jump = [\"space\"]",
            )
            .at("engine.toml", 0));
        }
        if keys.iter().any(|key| key.trim().is_empty()) {
            return Err(EngineError::new(
                "E028",
                format!("tecla vazia na ação {action}"),
                "remova a string vazia da lista de teclas",
            )
            .at("engine.toml", 0));
        }
    }
    Ok(())
}

fn is_action_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::is_action_name;

    #[test]
    fn action_names_are_lower_snake_case() {
        assert!(is_action_name("jump"));
        assert!(is_action_name("move_left2"));
        assert!(!is_action_name("Jump"));
        assert!(!is_action_name("1jump"));
        assert!(!is_action_name(""));
        assert!(!is_action_name("jump-now"));
    }
}
