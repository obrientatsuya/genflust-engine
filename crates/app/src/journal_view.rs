//! Projeções de leitura do diário (`status`/`resume`).

use std::path::Path;

use api::EngineError;

use super::{SessionEvent, current_task, files, read};

/// Resumo `engine status`: uma linha estÃƒÂ¡vel.
pub fn status_line(root: &Path) -> Result<String, EngineError> {
    let events = read(root)?;
    let cycles = events.iter().filter(|e| e.kind == "cycle").count();
    let last_status = events
        .iter()
        .rev()
        .find(|e| matches!(e.kind.as_str(), "check" | "cycle" | "test"));
    let check = match last_status {
        Some(e) if e.ok => "ok",
        Some(_) => "fail",
        None => "-",
    };
    let tests = events
        .iter()
        .rev()
        .find(|e| matches!(e.kind.as_str(), "test" | "cycle") && e.tests_total > 0)
        .map(|e| (e.tests_passed, e.tests_total))
        .unwrap_or((0, 0));
    let task = current_task(root);
    let task = if task.is_empty() { "-".into() } else { task };
    Ok(format!(
        "ciclo {cycles} | check {check} | {}/{} testes | tarefa: {task}",
        tests.0, tests.1
    ))
}

/// Valor estruturado de `engine resume` (tarefa, ÃƒÂºltimos ciclos, falhas, arquivos).
pub fn resume_value(root: &Path) -> Result<api::Value, EngineError> {
    use api::Value;
    let events = read(root)?;
    let task = current_task(root);
    let cycles: Vec<&SessionEvent> = events.iter().filter(|e| e.kind == "cycle").collect();
    let start = cycles.len().saturating_sub(5);
    let cycle_rows: Vec<Vec<Value>> = cycles
        .iter()
        .enumerate()
        .skip(start)
        .map(|(i, e)| vec![Value::i((i + 1) as i64), Value::Bool(e.ok)])
        .collect();
    let last = events
        .iter()
        .rev()
        .find(|e| matches!(e.kind.as_str(), "check" | "cycle" | "test"));
    let failure_rows: Vec<Vec<Value>> = match last {
        Some(e) if !e.ok => {
            if e.failures.is_empty() {
                vec![vec![
                    Value::s("E?"),
                    Value::s(""),
                    Value::i(0),
                    Value::s(format!("{} erro(s)", e.errors)),
                    Value::s("rode engine check"),
                ]]
            } else {
                e.failures
                    .iter()
                    .map(|f| {
                        vec![
                            Value::s(&f.code),
                            Value::s(&f.file),
                            Value::i(f.line as i64),
                            Value::s(&f.msg),
                            Value::s(&f.fix),
                        ]
                    })
                    .collect()
            }
        }
        _ => Vec::new(),
    };
    let changed = files::pending_changes(root)?;
    let changed_rows: Vec<Vec<Value>> = changed.iter().map(|path| vec![Value::s(path)]).collect();
    let next = if !failure_rows.is_empty() {
        "corrija os erros e rode engine cycle"
    } else if !changed.is_empty() {
        "rode engine cycle para validar as alteraÃƒÂ§ÃƒÂµes"
    } else {
        "defina a prÃƒÂ³xima mudanÃƒÂ§a e rode engine cycle"
    };
    Ok(Value::map(vec![
        (
            "task".into(),
            Value::s(if task.is_empty() { "-" } else { &task }),
        ),
        (
            "cycles".into(),
            Value::table(vec!["n".into(), "ok".into()], cycle_rows),
        ),
        (
            "failures".into(),
            Value::table(
                vec![
                    "code".into(),
                    "file".into(),
                    "line".into(),
                    "msg".into(),
                    "fix".into(),
                ],
                failure_rows,
            ),
        ),
        (
            "changed".into(),
            Value::table(vec!["path".into()], changed_rows),
        ),
        ("next".into(), Value::s(next)),
    ]))
}
