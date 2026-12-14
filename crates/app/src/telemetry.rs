//! Telemetria local opt-in (ENGINE_VISION2 §4.13): `engine telemetry
//! on|off|export`. Registra erros mais frequentes e ciclos por tarefa em
//! arquivo local (`out/telemetry.jsonl`) e exporta TOON determinístico.
//! Nada é enviado automaticamente; o export é manual.

use std::collections::BTreeMap;
use std::path::Path;

use api::{EngineError, Formatter, Value};
use serde::{Deserialize, Serialize};

pub const FILE: &str = "out/telemetry.jsonl";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Entry {
    Error { code: String },
    Cycle { task: String, ok: bool, errors: u64 },
}

pub fn enabled(root: &Path) -> bool {
    cli::EngineConfig::load(root)
        .map(|c| c.telemetry.enabled)
        .unwrap_or(false)
}

pub fn set_enabled(root: &Path, enabled: bool) -> Result<(), EngineError> {
    let path = root.join("engine.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| {
        EngineError::new(
            "E143",
            format!("não consegui ler engine.toml: {e}"),
            "crie engine.toml antes de ativar a telemetria",
        )
    })?;
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let flag = format!("enabled = {enabled}");
    let mut in_section = false;
    let mut found_section = false;
    let mut replaced = false;
    let mut out = Vec::new();
    for line in lines.drain(..) {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if in_section && !replaced {
                out.push(flag.clone());
                replaced = true;
            }
            in_section = trimmed == "[telemetry]";
            found_section |= in_section;
            out.push(line);
            continue;
        }
        if in_section && trimmed.starts_with("enabled") && trimmed.contains('=') {
            out.push(flag.clone());
            replaced = true;
            continue;
        }
        out.push(line);
    }
    if in_section && !replaced {
        out.push(flag.clone());
    }
    if !found_section {
        if !out.is_empty() && !out.last().is_some_and(|l| l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push("[telemetry]".into());
        out.push(flag);
    }
    let mut result = out.join("\n");
    result.push('\n');
    std::fs::write(&path, result).map_err(|e| {
        EngineError::new(
            "E143",
            format!("não consegui gravar engine.toml: {e}"),
            "verifique permissões do projeto",
        )
    })
}

pub fn record_error(root: &Path, errors: &[EngineError]) {
    if !enabled(root) || errors.is_empty() {
        return;
    }
    let entries: Vec<Entry> = errors
        .iter()
        .map(|e| Entry::Error {
            code: e.code.to_string(),
        })
        .collect();
    let _ = append(root, &entries);
}

pub fn record_cycle(root: &Path, ok: bool, errors: u64) {
    if !enabled(root) {
        return;
    }
    let task = crate::journal::current_task(root);
    let task = if task.is_empty() { "-".into() } else { task };
    let _ = append(root, &[Entry::Cycle { task, ok, errors }]);
}

fn append(root: &Path, entries: &[Entry]) -> Result<(), EngineError> {
    let path = root.join(FILE);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| io_err(&path, e))?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| io_err(&path, e))?;
    use std::io::Write;
    for entry in entries {
        let line = serde_json::to_string(entry).map_err(|e| {
            EngineError::new(
                "E143",
                format!("falha ao serializar telemetria: {e}"),
                "tente novamente",
            )
        })?;
        writeln!(file, "{line}").map_err(|e| io_err(&path, e))?;
    }
    Ok(())
}

pub fn export(root: &Path, fmt: &dyn Formatter, out: Option<&Path>) -> Result<i32, EngineError> {
    let path = root.join(FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(EngineError::new(
                "E143",
                "telemetria não encontrada (nada gravado)",
                "ative com engine telemetry on e rode engine cycle antes do export",
            ));
        }
        Err(e) => return Err(io_err(&path, e)),
    };
    let mut errors: BTreeMap<String, i64> = BTreeMap::new();
    let mut cycles: BTreeMap<String, (i64, i64, i64)> = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let entry: Entry = serde_json::from_str(line).map_err(|e| {
            EngineError::new(
                "E143",
                format!("telemetria inválida na linha {}: {e}", index + 1),
                "apague out/telemetry.jsonl e regenere",
            )
        })?;
        match entry {
            Entry::Error { code } => *errors.entry(code).or_default() += 1,
            Entry::Cycle {
                task,
                ok,
                errors: n,
            } => {
                let row = cycles.entry(task).or_default();
                row.0 += 1;
                if ok {
                    row.2 += 1;
                } else {
                    row.1 += 1;
                }
                let _ = n;
            }
        }
    }
    let mut error_rows: Vec<(String, i64)> = errors.into_iter().collect();
    error_rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let errors_table = Value::table(
        vec!["code".into(), "count".into()],
        error_rows
            .into_iter()
            .map(|(code, count)| vec![Value::s(code), Value::i(count)])
            .collect(),
    );
    let cycles_table = Value::table(
        vec!["task".into(), "cycles".into(), "ok".into(), "fail".into()],
        cycles
            .into_iter()
            .map(|(task, (total, fail, pass))| {
                vec![
                    Value::s(task),
                    Value::i(total),
                    Value::i(pass),
                    Value::i(fail),
                ]
            })
            .collect(),
    );
    let value = Value::map(vec![
        ("errors".into(), errors_table),
        ("cycles".into(), cycles_table),
    ]);
    let rendered = fmt.format("telemetry", &value);
    if let Some(out) = out {
        if let Some(parent) = out.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| io_err(out, e))?;
        }
        std::fs::write(out, rendered).map_err(|e| io_err(out, e))?;
    } else {
        print!("{rendered}");
    }
    Ok(0)
}

fn io_err(path: &Path, e: std::io::Error) -> EngineError {
    EngineError::new(
        "E143",
        format!("telemetria {}: {e}", path.display()),
        "verifique permissões e o caminho out/telemetry.jsonl",
    )
}
