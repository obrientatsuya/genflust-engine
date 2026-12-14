//! Leitura do log JSONL + cursor de `--since last` (ENGINE_VISION2 §4.14).

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;

use api::{EngineError, Value};

use super::LogFilter;
use super::io_error;
pub fn read(path: &Path, filter: &LogFilter) -> Result<Vec<Vec<Value>>, EngineError> {
    let (rows, _) = read_from(path, filter, 0)?;
    Ok(rows)
}

/// Delta `log --since last`: lÃª sÃ³ eventos apÃ³s o cursor local (linhas
/// acrescentadas) e atualiza o cursor. Log rotacionado/reduzido recomeÃ§a do 0.
pub fn read_since(path: &Path, filter: &LogFilter) -> Result<Vec<Vec<Value>>, EngineError> {
    let cursor_path = path.with_extension("cursor");
    let previous: usize = match fs::read_to_string(&cursor_path) {
        Ok(text) => text.trim().parse().unwrap_or(0),
        Err(_) => 0,
    };
    let (_, total) = read_from(path, filter, usize::MAX)?;
    let start = if previous > total { 0 } else { previous };
    let (rows, _) = read_from(path, filter, start)?;
    if let Some(parent) = cursor_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| io_error("criar cursor", &cursor_path, e))?;
    }
    fs::write(&cursor_path, total.to_string())
        .map_err(|e| io_error("gravar cursor", &cursor_path, e))?;
    Ok(rows)
}

fn read_from(
    path: &Path,
    filter: &LogFilter,
    start: usize,
) -> Result<(Vec<Vec<Value>>, usize), EngineError> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(EngineError::new(
                "E107",
                format!("log nÃ£o encontrado: {}", path.display()),
                "rode engine run --log para gerar a trilha",
            ));
        }
        Err(e) => return Err(io_error("abrir log", path, e)),
    };
    let mut rows = Vec::new();
    let mut total = 0usize;
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line_no = index + 1;
        let line = line.map_err(|e| io_error("ler log", path, e))?;
        if line.trim().is_empty() {
            continue;
        }
        let event_index = total;
        total += 1;
        if event_index < start {
            continue;
        }
        let event: serde_json::Value = serde_json::from_str(&line).map_err(|e| {
            EngineError::new(
                "E107",
                format!("JSONL invÃ¡lido em {}:{line_no}: {e}", path.display()),
                "apague a linha corrompida ou regenere o log com engine run --log",
            )
            .at(path.display().to_string(), line_no)
        })?;
        if !filter.matches(&event) {
            continue;
        }
        let payload = event
            .get("payload")
            .map(|payload| payload.to_string())
            .unwrap_or_default();
        rows.push(vec![
            Value::s(
                event
                    .get("kind")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(""),
            ),
            Value::i(
                event
                    .get("tick")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0) as i64,
            ),
            Value::s(
                event
                    .get("origin")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(""),
            ),
            Value::i(
                event
                    .get("sequence")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0) as i64,
            ),
            Value::s(payload),
        ]);
    }
    Ok((rows, total))
}
