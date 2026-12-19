//! Per-consumer MCP state: client identity sanitisation, safe read-filter
//! validation and isolated delta/task baselines under `out/mcp/<client>/`.
use std::path::{Path, PathBuf};

use api::{EngineError, Value};
use serde_json::{Value as Json, json};

use crate::mcp_backend::McpHost;

pub(super) fn client_name(args: &Json) -> String {
    for key in ["client", "_client", "consumer"] {
        if let Some(raw) = args.get(key).and_then(Json::as_str) {
            return sanitize_client(raw);
        }
    }
    "default".into()
}

pub(super) fn sanitize_client(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        .take(32)
        .collect();
    if cleaned.is_empty() {
        "default".into()
    } else {
        cleaned
    }
}

/// Server-side read filter allowlist: `tag:<name>`, `name:<key>` or `id:<n>`.
/// Rejects traversal, control chars and oversized queries before touching any
/// project state (hostile input is contained with a stable diagnostic).
pub(super) fn validate_filter(filter: Option<&str>) -> Result<Option<String>, EngineError> {
    let Some(raw) = filter else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 80 || trimmed.chars().any(|c| c.is_control()) {
        return Err(invalid("filtro inválido ou grande demais"));
    }
    let Some((kind, value)) = trimmed.split_once(':') else {
        return Err(invalid(
            "filtro inválido: use tag:nome, name:nome ou id:numero",
        ));
    };
    if value.is_empty() {
        return Err(invalid("filtro inválido: valor vazio"));
    }
    match kind {
        "id" => {
            value
                .parse::<u64>()
                .map_err(|_| invalid("filtro id inválido: use id:numero"))?;
        }
        "tag" | "name" => {
            if value.len() > 64
                || value.contains('/')
                || value.contains('\\')
                || value.contains("..")
                || !value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
            {
                return Err(invalid(
                    "filtro fora do allowlist: use apenas [a-z0-9_-] em tag:/name:",
                ));
            }
        }
        _ => {
            return Err(invalid(
                "filtro inválido: use tag:nome, name:nome ou id:numero",
            ));
        }
    }
    Ok(Some(trimmed.to_string()))
}

fn invalid(msg: &str) -> EngineError {
    EngineError::new(
        "E106",
        msg,
        "use tag:nome, name:nome ou id:numero (sem caminhos)",
    )
}

pub(super) fn client_dir(host: &McpHost) -> PathBuf {
    let client = sanitize_client(&host.current_client);
    host.root.join("out").join("mcp").join(client)
}

/// Compute a delta against this consumer's own baseline, then persist the
/// new baseline and task identity under `out/mcp/<client>/` (other clients'
/// files are never touched).
pub(super) fn state_delta(
    host: &mut McpHost,
    filter: Option<&str>,
    _state_full: bool,
    current: Value,
) -> Result<Value, EngineError> {
    let dir = client_dir(host);
    let key = filter
        .unwrap_or("")
        .bytes()
        .fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
    let path = dir.join(format!("state_{key:016x}.json"));
    let baseline: Option<(Vec<String>, Vec<Vec<String>>)> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Json>(&text).ok())
        .and_then(parse_baseline);
    let Value::Table { fields, rows } = current else {
        return Ok(current);
    };
    let current_rows: Vec<Vec<String>> = rows
        .iter()
        .map(|row| row.iter().map(cell_text).collect())
        .collect();
    let mut out_rows: Vec<Vec<Value>> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    if let Some((_, old_rows)) = &baseline {
        let old_map: std::collections::BTreeMap<String, &Vec<String>> =
            old_rows.iter().map(|row| (row_key(row), row)).collect();
        for row in &current_rows {
            let k = row_key(row);
            seen.insert(k.clone());
            match old_map.get(&k) {
                None => out_rows.push(delta_row("new", row)),
                Some(old) if *old != row => out_rows.push(delta_row("changed", row)),
                Some(_) => {}
            }
        }
        for old in old_rows {
            if !seen.contains(&row_key(old)) {
                out_rows.push(delta_row("removed", old));
            }
        }
    } else {
        for row in &current_rows {
            out_rows.push(delta_row("new", row));
        }
    }
    save_baseline(host, &dir, &path, &fields, &current_rows)?;
    let mut out_fields = vec!["change".to_string()];
    out_fields.extend(fields);
    Ok(Value::Table {
        fields: out_fields,
        rows: out_rows,
    })
}

fn save_baseline(
    host: &McpHost,
    dir: &PathBuf,
    path: &PathBuf,
    fields: &[String],
    rows: &[Vec<String>],
) -> Result<(), EngineError> {
    std::fs::create_dir_all(dir).map_err(|e| io_err("criar baseline MCP", dir, e))?;
    let body = json!({"fields": fields, "rows": rows});
    std::fs::write(path, body.to_string()).map_err(|e| io_err("gravar baseline MCP", path, e))?;
    let session = dir.join("session.json");
    let task = crate::journal::current_task(&host.root);
    let identity = json!({
        "client": sanitize_client(&host.current_client),
        "seed": host.seed,
        "task": task,
    });
    std::fs::write(&session, identity.to_string())
        .map_err(|e| io_err("gravar identidade MCP", &session, e))
}

fn parse_baseline(value: Json) -> Option<(Vec<String>, Vec<Vec<String>>)> {
    let fields: Vec<String> = value
        .get("fields")?
        .as_array()?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    let rows: Vec<Vec<String>> = value
        .get("rows")?
        .as_array()?
        .iter()
        .map(|row| {
            row.as_array()
                .map(|cells| {
                    cells
                        .iter()
                        .map(|c| c.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect();
    Some((fields, rows))
}

fn row_key(row: &[String]) -> String {
    if row.len() > 1 {
        format!("{}|{}", row[0], row[1])
    } else {
        row.first().cloned().unwrap_or_default()
    }
}

fn delta_row(change: &str, row: &[String]) -> Vec<Value> {
    let mut out = vec![Value::s(change)];
    for cell in row {
        out.push(Value::s(cell));
    }
    out
}

fn cell_text(value: &Value) -> String {
    match value {
        Value::Str(s) => s.clone(),
        Value::Int(i) => i.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn io_err(what: &str, path: &Path, e: std::io::Error) -> EngineError {
    EngineError::new(
        "E144",
        format!("{what} {}: {e}", path.display()),
        "verifique permissões de out/",
    )
}
