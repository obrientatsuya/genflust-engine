//! `engine art todo [nome] [tamanho] [frames] [descrição]` (ENGINE_VISION2
//! §4.8): registra arte pendente em `ART_TODO.md`; o agente nunca gera pixels.
//! Sem nome, lista pendências do arquivo + sprites ausentes referenciados.

use std::collections::BTreeSet;
use std::path::Path;

use api::{EngineError, Formatter, Value};
use core::DEFAULT_SEED;

use crate::Project;

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    action: Option<&str>,
    name: Option<&str>,
    extra: &[String],
) -> Result<i32, EngineError> {
    if action != Some("todo") {
        return Err(EngineError::new(
            "E149",
            "art exige a ação todo",
            "use engine art todo ou engine art todo <nome> [16x16] [4] [descrição]",
        ));
    }
    match name {
        Some(name) => register(root, fmt, name, extra),
        None => list(root, fmt),
    }
}

fn list(root: &Path, fmt: &dyn Formatter) -> Result<i32, EngineError> {
    let text = std::fs::read_to_string(root.join("ART_TODO.md")).unwrap_or_default();
    let mut names = BTreeSet::new();
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("## ") {
            let name = rest.trim();
            if !name.is_empty() {
                names.insert(name.to_string());
            }
        }
    }
    let mut missing = Vec::new();
    if let Ok(project) = Project::build(root, DEFAULT_SEED) {
        let world = project.world.lock().expect("poisoned");
        let registry = project.registry.lock().expect("poisoned");
        missing = crate::observe::missing_assets(&world, &registry);
    }
    let rows: Vec<Vec<Value>> = names
        .iter()
        .map(|name| vec![Value::s(name), Value::s("registered")])
        .chain(
            missing
                .iter()
                .map(|name| vec![Value::s(name), Value::s("missing")]),
        )
        .collect();
    print!(
        "{}",
        fmt.format(
            "art",
            &Value::table(vec!["name".into(), "state".into()], rows)
        )
    );
    Ok(0)
}

fn register(
    root: &Path,
    fmt: &dyn Formatter,
    name: &str,
    extra: &[String],
) -> Result<i32, EngineError> {
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        return Err(EngineError::new(
            "E149",
            format!("nome de arte inválido: {name}"),
            "use lower_snake_case (a-z, 0-9, _ ou -)",
        ));
    }
    let path = root.join("ART_TODO.md");
    let mut text = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        "# Arte pendente\n\nPlaceholders são esperados até a arte humana chegar.\n".into()
    });
    let already = text.lines().any(|line| line.trim() == format!("## {name}"));
    if !already {
        let size = extra
            .first()
            .filter(|s| s.contains('x'))
            .cloned()
            .unwrap_or_else(|| "8x8".into());
        let frames = extra
            .iter()
            .find(|s| s.parse::<u32>().is_ok())
            .cloned()
            .unwrap_or_else(|| "1".into());
        let desc = extra
            .iter()
            .filter(|s| s.as_str() != size && s.parse::<u32>().is_err())
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        text.push_str(&format!(
            "\n## {name}\n- size: {size}\n- frames: {frames}\n- description: {}\n",
            if desc.is_empty() { "TODO" } else { &desc }
        ));
        std::fs::write(&path, text).map_err(|e| {
            EngineError::new(
                "E149",
                format!("não consegui gravar ART_TODO.md: {e}"),
                "verifique permissões do projeto",
            )
        })?;
    }
    print!(
        "{}",
        fmt.format(
            "art",
            &Value::table(
                vec!["name".into(), "state".into()],
                vec![vec![
                    Value::s(name),
                    Value::s(if already { "exists" } else { "registered" }),
                ]],
            )
        )
    );
    Ok(0)
}
