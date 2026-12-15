//! File snapshot scanning and session-journal action parsing for Live View.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use live::agent::AgentAction;

use super::FileSnap;

pub(super) fn action_from_journal(value: &serde_json::Value) -> Option<AgentAction> {
    let kind = value.get("kind")?.as_str()?;
    let ok = value.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let errors = value.get("errors").and_then(|v| v.as_u64()).unwrap_or(0);
    let passed = value
        .get("tests_passed")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let total = value
        .get("tests_total")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let task = value.get("task").and_then(|v| v.as_str()).unwrap_or("");
    let first_fail = value
        .get("failures")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .map(|f| {
            let file = f.get("file").and_then(|v| v.as_str()).unwrap_or("");
            let msg = f.get("msg").and_then(|v| v.as_str()).unwrap_or("");
            if file.is_empty() {
                msg.to_string()
            } else {
                format!("{file}: {msg}")
            }
        });
    let (action_kind, detail) = match kind {
        "check" => {
            let detail = if ok {
                "no errors".to_string()
            } else {
                format!(
                    "{} error(s){}",
                    errors,
                    first_fail
                        .as_ref()
                        .map(|m| format!(" | {m}"))
                        .unwrap_or_default()
                )
            };
            (if ok { "check_ok" } else { "check_fail" }, detail)
        }
        "test" => {
            let detail = if ok {
                format!("{passed}/{total} scenarios passed")
            } else {
                format!(
                    "{passed}/{total} passed{}",
                    first_fail
                        .as_ref()
                        .map(|m| format!(" | {m}"))
                        .unwrap_or_default()
                )
            };
            (if ok { "test_pass" } else { "test_fail" }, detail)
        }
        "cycle" => {
            let detail = if ok {
                format!("ok | {passed}/{total} scenarios")
            } else {
                format!(
                    "failed | {} issue(s){}",
                    errors,
                    first_fail
                        .as_ref()
                        .map(|m| format!(" | {m}"))
                        .unwrap_or_default()
                )
            };
            (if ok { "cycle_ok" } else { "cycle_fail" }, detail)
        }
        _ => return None,
    };
    let mut action = AgentAction::new(action_kind, task, &detail);
    action.origin = "engine".into();
    Some(action)
}

pub(super) fn scan_files(root: &Path) -> BTreeMap<String, FileSnap> {
    let mut paths = Vec::new();
    collect(root, &mut paths);
    paths.sort();
    let mut out = BTreeMap::new();
    for path in paths {
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let rel = rel.to_string_lossy().replace('\\', "/");
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let hash = fnv1a(&bytes);
        let text = if bytes.len() <= 512 * 1024 {
            String::from_utf8(bytes).ok()
        } else {
            None
        };
        out.insert(rel, FileSnap { hash, text });
    }
    out
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if path.is_dir() {
            if matches!(
                name,
                "out" | "target" | ".git" | ".gitnexus" | "node_modules" | "types"
            ) {
                continue;
            }
            collect(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
