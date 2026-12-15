//! Diário local da sessão (ENGINE_VISION2 §4.14 `status`/`resume`): eventos
//! determinísticos em `out/session.jsonl` (sem timestamps) + impressão digital
//! dos arquivos para detectar alterações desde o último comando.

use std::path::{Path, PathBuf};

use api::EngineError;
use serde::{Deserialize, Serialize};

use crate::testcmd::Failure;

#[path = "journal_files.rs"]
mod files;

pub const JOURNAL_FILE: &str = "out/session.jsonl";
const MAX_EVENTS: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FailRow {
    pub code: String,
    pub file: String,
    pub line: usize,
    pub msg: String,
    pub fix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionEvent {
    pub kind: String,
    pub ok: bool,
    #[serde(default)]
    pub errors: u64,
    #[serde(default)]
    pub tests_passed: u64,
    #[serde(default)]
    pub tests_total: u64,
    #[serde(default)]
    pub task: String,
    #[serde(default)]
    pub failures: Vec<FailRow>,
    #[serde(default)]
    pub files: Vec<String>,
}

pub fn path(root: &Path) -> PathBuf {
    root.join(JOURNAL_FILE)
}

pub fn current_task(root: &Path) -> String {
    if let Ok(config) = cli::EngineConfig::load(root)
        && let Some(task) = config.task
        && !task.trim().is_empty()
    {
        return task.trim().to_string();
    }
    if let Ok(text) = std::fs::read_to_string(root.join("TASK.md"))
        && let Some(line) = text
            .lines()
            .map(|l| l.trim().trim_start_matches('#').trim())
            .find(|l| !l.is_empty())
    {
        return line.to_string();
    }
    if let Ok(task) = std::env::var("ENGINE_TASK")
        && !task.trim().is_empty()
    {
        return task.trim().to_string();
    }
    String::new()
}

pub fn read(root: &Path) -> Result<Vec<SessionEvent>, EngineError> {
    let path = path(root);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(files::io_err("ler diário da sessão", &path, e)),
    };
    let mut events = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let event: SessionEvent = serde_json::from_str(line).map_err(|e| {
            EngineError::new(
                "E142",
                format!("linha {} inválida em out/session.jsonl: {e}", index + 1),
                "apague out/session.jsonl para recomeçar o diário",
            )
        })?;
        events.push(event);
    }
    Ok(events)
}

fn append(root: &Path, event: &SessionEvent) -> Result<(), EngineError> {
    let mut events = read(root)?;
    events.push(event.clone());
    if events.len() > MAX_EVENTS {
        events.drain(0..events.len() - MAX_EVENTS);
    }
    let path = path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| files::io_err("criar out/", parent, e))?;
    }
    let mut text = String::new();
    for item in &events {
        let line = serde_json::to_string(item).map_err(|e| {
            EngineError::new(
                "E142",
                format!("falha ao serializar sessão: {e}"),
                "regenere out/",
            )
        })?;
        text.push_str(&line);
        text.push('\n');
    }
    std::fs::write(&path, text).map_err(|e| files::io_err("gravar diário da sessão", &path, e))
}

fn record_event(root: &Path, mut event: SessionEvent) -> Result<(), EngineError> {
    event.task = current_task(root);
    event.files = files::pending_changes(root)?;
    files::save_baseline(root)?;
    append(root, &event)
}

pub fn record_check(root: &Path, errors: &[EngineError]) -> Result<(), EngineError> {
    let failures = errors
        .iter()
        .map(|e| FailRow {
            code: e.code.to_string(),
            file: e.file.clone(),
            line: e.line,
            msg: e.msg.clone(),
            fix: e.fix.clone(),
        })
        .collect();
    record_event(
        root,
        SessionEvent {
            kind: "check".into(),
            ok: errors.is_empty(),
            errors: errors.len() as u64,
            failures,
            ..SessionEvent::default()
        },
    )
}

pub fn record_test(
    root: &Path,
    passed: u64,
    total: u64,
    failures: &[Failure],
) -> Result<(), EngineError> {
    let rows = failures
        .iter()
        .map(|f| FailRow {
            code: "TEST".into(),
            file: f.test.clone(),
            line: f.frame as usize,
            msg: format!("expected {} actual {}", f.expected, f.actual),
            fix: "ajuste o comportamento ou a expectativa e rode engine cycle".into(),
        })
        .collect();
    record_event(
        root,
        SessionEvent {
            kind: "test".into(),
            ok: failures.is_empty(),
            errors: failures.len() as u64,
            tests_passed: passed,
            tests_total: total,
            failures: rows,
            ..SessionEvent::default()
        },
    )
}

pub fn record_cycle(
    root: &Path,
    ok: bool,
    check_errors: &[EngineError],
    passed: u64,
    total: u64,
    failures: &[Failure],
) -> Result<(), EngineError> {
    let mut rows: Vec<FailRow> = check_errors
        .iter()
        .map(|e| FailRow {
            code: e.code.to_string(),
            file: e.file.clone(),
            line: e.line,
            msg: e.msg.clone(),
            fix: e.fix.clone(),
        })
        .collect();
    rows.extend(failures.iter().map(|f| FailRow {
        code: "TEST".into(),
        file: f.test.clone(),
        line: f.frame as usize,
        msg: format!("expected {} actual {}", f.expected, f.actual),
        fix: "ajuste o comportamento ou a expectativa e rode engine cycle".into(),
    }));
    record_event(
        root,
        SessionEvent {
            kind: "cycle".into(),
            ok,
            errors: rows.len() as u64,
            tests_passed: passed,
            tests_total: total,
            failures: rows,
            ..SessionEvent::default()
        },
    )
}

#[path = "journal_view.rs"]
mod view;

pub use view::{resume_value, status_line};
