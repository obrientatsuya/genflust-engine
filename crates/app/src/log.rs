//! Log de observação append-only em JSONL (ENG-02-06): grava envelopes do
//! `events::EventBus` e consulta com filtros. TOON continua sendo a exibição
//! final; JSONL é só transporte/gravação.

use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use api::{EngineError, Value};
use events::Event;

const MAX_BYTES: u64 = 1_048_576;

pub fn default_path(root: &Path) -> PathBuf {
    root.join("out").join("log.jsonl")
}

/// Filtro de consulta: `kind:x`, `tick:N` ou `tick:a-b` (inclusivo).
#[derive(Debug, Default, Clone)]
pub struct LogFilter {
    kind: Option<String>,
    ticks: Option<(u64, u64)>,
}

impl LogFilter {
    pub fn parse(filter: Option<&str>) -> Result<Self, EngineError> {
        let Some(filter) = filter else {
            return Ok(Self::default());
        };
        let Some((field, value)) = filter.split_once(':') else {
            return Err(invalid_filter(filter));
        };
        match field {
            "kind" if !value.is_empty() => Ok(Self {
                kind: Some(value.to_string()),
                ticks: None,
            }),
            "tick" => {
                let (start, end) = match value.split_once('-') {
                    Some((start, end)) => {
                        let start = start.parse().map_err(|_| invalid_filter(filter))?;
                        let end = end.parse().map_err(|_| invalid_filter(filter))?;
                        (start, end)
                    }
                    None => {
                        let tick = value.parse().map_err(|_| invalid_filter(filter))?;
                        (tick, tick)
                    }
                };
                if start > end {
                    return Err(invalid_filter(filter));
                }
                Ok(Self {
                    kind: None,
                    ticks: Some((start, end)),
                })
            }
            _ => Err(invalid_filter(filter)),
        }
    }

    fn matches(&self, event: &serde_json::Value) -> bool {
        if let Some(kind) = &self.kind
            && event.get("kind").and_then(serde_json::Value::as_str) != Some(kind)
        {
            return false;
        }
        if let Some((start, end)) = self.ticks {
            let Some(tick) = event.get("tick").and_then(serde_json::Value::as_u64) else {
                return false;
            };
            if tick < start || tick > end {
                return false;
            }
        }
        true
    }
}

pub fn append(path: &Path, events: &[Event]) -> Result<(), EngineError> {
    append_with_limit(path, events, MAX_BYTES)
}

pub fn append_with_limit(path: &Path, events: &[Event], max_bytes: u64) -> Result<(), EngineError> {
    if events.is_empty() {
        return Ok(());
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| io_error("criar diretório do log", parent, e))?;
    }
    let mut payload = String::new();
    for event in events {
        payload.push_str(&fmt_json::line(&event_value(event)));
        payload.push('\n');
    }
    if let Ok(metadata) = fs::metadata(path)
        && metadata.len() + payload.len() as u64 > max_bytes
    {
        rotate(path)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| io_error("abrir log", path, e))?;
    file.write_all(payload.as_bytes())
        .and_then(|()| file.flush())
        .map_err(|e| io_error("gravar log", path, e))
}

pub fn read(path: &Path, filter: &LogFilter) -> Result<Vec<Vec<Value>>, EngineError> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(EngineError::new(
                "E107",
                format!("log não encontrado: {}", path.display()),
                "rode engine run --log para gerar a trilha",
            ));
        }
        Err(e) => return Err(io_error("abrir log", path, e)),
    };
    let mut rows = Vec::new();
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line_no = index + 1;
        let line = line.map_err(|e| io_error("ler log", path, e))?;
        if line.trim().is_empty() {
            continue;
        }
        let event: serde_json::Value = serde_json::from_str(&line).map_err(|e| {
            EngineError::new(
                "E107",
                format!("JSONL inválido em {}:{line_no}: {e}", path.display()),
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
    Ok(rows)
}

fn event_value(event: &Event) -> Value {
    Value::map(vec![
        ("kind".into(), Value::s(&event.kind)),
        ("tick".into(), Value::i(event.tick as i64)),
        ("origin".into(), Value::s(&event.origin)),
        ("sequence".into(), Value::i(event.sequence as i64)),
        ("payload".into(), event.payload.clone()),
    ])
}

fn rotate(path: &Path) -> Result<(), EngineError> {
    let mut rotated = path.as_os_str().to_os_string();
    rotated.push(".1");
    let rotated = PathBuf::from(rotated);
    if rotated.exists() {
        fs::remove_file(&rotated).map_err(|e| io_error("remover log antigo", &rotated, e))?;
    }
    if path.exists() {
        fs::rename(path, &rotated).map_err(|e| io_error("rotacionar log", path, e))?;
    }
    Ok(())
}

fn invalid_filter(filter: &str) -> EngineError {
    EngineError::new(
        "E106",
        format!("filtro de log inválido: {filter}"),
        "use kind:nome, tick:N ou tick:a-b",
    )
}

fn io_error(context: &str, path: &Path, error: std::io::Error) -> EngineError {
    EngineError::new(
        "E107",
        format!("{context} {}: {error}", path.display()),
        "verifique permissões e o caminho de out/log.jsonl",
    )
}

#[cfg(test)]
mod tests {
    use super::{LogFilter, append_with_limit, read};
    use api::Value;
    use events::Event;

    fn event(kind: &str, tick: u64, sequence: u64) -> Event {
        Event {
            kind: kind.to_string(),
            tick,
            origin: "engine".to_string(),
            sequence,
            payload: Value::s("x"),
        }
    }

    fn temp(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("genflust-log-{}-{tag}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn append_and_filter_jsonl() {
        let dir = temp("filter");
        let path = dir.join("log.jsonl");
        append_with_limit(
            &path,
            &[event("a", 1, 0), event("b", 2, 1), event("a", 3, 2)],
            u64::MAX,
        )
        .unwrap();
        let all = read(&path, &LogFilter::default()).unwrap();
        assert_eq!(all.len(), 3);
        let only_a = read(&path, &LogFilter::parse(Some("kind:a")).unwrap()).unwrap();
        assert_eq!(only_a.len(), 2);
        let tick = read(&path, &LogFilter::parse(Some("tick:2-3")).unwrap()).unwrap();
        assert_eq!(tick.len(), 2);
        assert!(LogFilter::parse(Some("bogus")).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn rotates_when_limit_exceeded() {
        let dir = temp("rotate");
        let path = dir.join("log.jsonl");
        append_with_limit(&path, &[event("a", 1, 0)], u64::MAX).unwrap();
        append_with_limit(&path, &[event("b", 2, 1)], 10).unwrap();
        assert!(path.exists());
        assert!(dir.join("log.jsonl.1").exists());
        std::fs::remove_dir_all(&dir).ok();
    }
}
