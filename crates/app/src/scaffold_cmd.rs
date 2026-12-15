//! `engine scaffold system|entity|controller|scene <nome>` (ENGINE_VISION2
//! §4.15): gera Luau para comportamento e TOML para dados, com tipos/TODOs.
//! Nunca sobrescreve arquivo existente (R18).

use std::path::Path;

use api::{EngineError, Formatter, Value};

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    action: Option<&str>,
    name: Option<&str>,
) -> Result<i32, EngineError> {
    let action = action.unwrap_or("");
    let name = name.unwrap_or("");
    if !valid_name(name) {
        return Err(EngineError::new(
            "E149",
            format!("nome de scaffold inválido: {name}"),
            "use lower_snake_case (a-z, 0-9, _ ou -)",
        ));
    }
    let (rel, body) = match action {
        "controller" => (
            format!("controllers/{name}.luau"),
            format!(
                "--!strict\n-- TODO: {name} controller (ENGINE_VISION2 §3.7)\nlocal M = {{}}\n\nfunction M.load(self, e: number)\nend\n\nfunction M.update(self, e: number, dt: number)\nend\n\nfunction M.on_message(self, e: number, name: string, payload: any)\nend\n\nfunction M.on_event(self, e: number, origin: number, name: string, payload: any)\nend\n\nfunction M.unload(self, e: number)\nend\n\nreturn M\n"
            ),
        ),
        "system" => (
            format!("systems/{name}.luau"),
            format!(
                "--!strict\n-- TODO: {name} system; rode em lote no Rust quando virar hot path.\nlocal M = {{}}\n\nfunction M.update(world: any, dt: number)\nend\n\nreturn M\n"
            ),
        ),
        "entity" => (
            format!("entities/{name}.toml"),
            format!(
                "schema = 1\nname = \"{name}\"\ntags = [\"{name}\"]\n\n[components.transform]\nx = 0\ny = 0\n"
            ),
        ),
        "scene" => (
            format!("scenes/{name}.toml"),
            format!(
                "schema = 1\nname = \"{name}\"\n\n[[entities]]\nkey = \"{name}\"\ntags = [\"{name}\"]\n[entities.components.transform]\nx = 0\ny = 0\n"
            ),
        ),
        other => {
            return Err(EngineError::new(
                "E149",
                format!("scaffold desconhecido: {other}"),
                "use engine scaffold system|entity|controller|scene <nome>",
            ));
        }
    };
    let path = root.join(&rel);
    if path.exists() {
        return Err(EngineError::new(
            "E149",
            format!("arquivo já existe: {rel}"),
            "escolha outro nome ou remova o arquivo antes de gerar",
        ));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            EngineError::new(
                "E149",
                format!("não consegui criar {}: {e}", parent.display()),
                "verifique permissões do projeto",
            )
        })?;
    }
    std::fs::write(&path, body).map_err(|e| {
        EngineError::new(
            "E149",
            format!("não consegui gravar {rel}: {e}"),
            "verifique permissões do projeto",
        )
    })?;
    print!(
        "{}",
        fmt.format(
            "scaffold",
            &Value::table(
                vec!["kind".into(), "file".into()],
                vec![vec![Value::s(action), Value::s(rel)]],
            )
        )
    );
    Ok(0)
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}
