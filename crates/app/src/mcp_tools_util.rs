//! Helpers compartilhados das tools MCP (tabela de erros e parsing de args).

use api::{EngineError, Value};
use serde_json::Value as Json;
pub(super) fn error_table(errors: &[EngineError]) -> Value {
    Value::table(
        vec![
            "code".into(),
            "file".into(),
            "line".into(),
            "msg".into(),
            "fix".into(),
        ],
        errors
            .iter()
            .map(|e| {
                vec![
                    Value::s(e.code),
                    Value::s(&e.file),
                    Value::i(e.line as i64),
                    Value::s(&e.msg),
                    Value::s(&e.fix),
                ]
            })
            .collect(),
    )
}

pub(super) fn parse_expects(args: &Json) -> Vec<String> {
    match args.get("expect") {
        Some(Json::String(s)) if !s.trim().is_empty() => vec![s.clone()],
        Some(Json::Array(items)) => items
            .iter()
            .filter_map(Json::as_str)
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

pub(super) fn parse_frames(args: &Json) -> Vec<u64> {
    match args.get("frames") {
        Some(Json::Array(items)) => {
            let frames: Vec<u64> = items.iter().filter_map(Json::as_u64).collect();
            if !frames.is_empty() {
                return frames;
            }
        }
        Some(Json::String(s)) => {
            let frames: Vec<u64> = s
                .split(',')
                .filter_map(|part| part.trim().parse().ok())
                .collect();
            if !frames.is_empty() {
                return frames;
            }
        }
        Some(Json::Number(n)) => {
            if let Some(f) = n.as_u64() {
                return vec![0, f];
            }
        }
        _ => {}
    }
    vec![0, 10, 20, 30]
}

pub(super) fn safe_rel(rel: &str) -> Result<std::path::PathBuf, EngineError> {
    let p = std::path::Path::new(rel);
    if rel.is_empty()
        || p.is_absolute()
        || p.components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(EngineError::new(
            "E144",
            format!("caminho fora do projeto: {rel}"),
            "use caminho relativo dentro do projeto (ex.: out/snap.toml)",
        ));
    }
    Ok(p.to_path_buf())
}
