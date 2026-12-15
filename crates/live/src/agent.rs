//! Agent activity trace shared by the interactive Live View and tests:
//! append-only JSONL in `out/live-events.jsonl` (explicit signals such as
//! selection, window clicks and replay) plus automatic engine signals.
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const TRACE_FILE: &str = "out/live-events.jsonl";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AgentAction {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub window: String,
    #[serde(default)]
    pub x: Option<i32>,
    #[serde(default)]
    pub y: Option<i32>,
    #[serde(default)]
    pub tick: u64,
    #[serde(default)]
    pub tone: Option<String>,
    #[serde(default)]
    pub origin: String,
}

impl AgentAction {
    pub fn new(kind: &str, target: &str, detail: &str) -> Self {
        Self {
            kind: kind.to_string(),
            target: target.to_string(),
            detail: detail.to_string(),
            origin: "agent".into(),
            ..Self::default()
        }
    }

    /// Semantic tone: `ok`, `error`, `change`, `new`, or `neutral`.
    pub fn tone(&self) -> &'static str {
        if let Some(tone) = &self.tone {
            return match tone.as_str() {
                "ok" => "ok",
                "error" | "err" => "error",
                "change" | "warn" => "change",
                "new" | "info" => "new",
                _ => "neutral",
            };
        }
        match self.kind.as_str() {
            "check_ok" | "cycle_ok" | "test_pass" | "task_done" | "ok" | "done" => "ok",
            "error" | "check_fail" | "cycle_fail" | "test_fail" | "fail" => "error",
            "prop_change" | "attribute" | "change" | "code_change" | "file_change"
            | "test_change" | "scene_change" => "change",
            "select" | "component_add" | "entity_add" | "test_add" | "test_create" | "replay"
            | "window_click" | "new" | "reload" => "new",
            _ => "neutral",
        }
    }

    pub fn tone_color(&self, theme: &crate::theme::Theme) -> u8 {
        match self.tone() {
            "ok" => theme.ok,
            "error" => theme.error,
            "change" => theme.change,
            "new" => theme.new,
            "neutral" => theme.muted,
            _ => theme.muted,
        }
    }

    /// Plain verb shown in the feed.
    pub fn verb(&self) -> String {
        match self.kind.as_str() {
            "prop_change" | "attribute" => "attribute".into(),
            "component_add" => "component add".into(),
            "component_remove" => "component remove".into(),
            "test_add" | "test_create" => "test add".into(),
            "test_change" => "test change".into(),
            "test_pass" | "test_fail" | "test" => "test".into(),
            "check_ok" | "check_fail" | "check" => "check".into(),
            "cycle_ok" | "cycle_fail" | "cycle" => "cycle".into(),
            "window_click" => "window click".into(),
            "entity_add" => "entity add".into(),
            "code_change" | "file_change" | "scene_change" => "change".into(),
            "task_done" => "task done".into(),
            other => other.replace('_', " "),
        }
    }

    /// One-line description combining target and detail for compact views.
    pub fn line(&self) -> String {
        match (self.target.is_empty(), self.detail.is_empty()) {
            (true, true) => self.verb(),
            (false, true) => format!("{} / {}", self.verb(), self.target),
            (true, false) => format!("{} / {}", self.verb(), self.detail),
            (false, false) => format!("{} / {} / {}", self.verb(), self.target, self.detail),
        }
    }
}

pub fn trace_path(root: &Path) -> PathBuf {
    root.join(TRACE_FILE)
}

/// Append one explicit action to `out/live-events.jsonl`.
pub fn append_action(root: &Path, action: &AgentAction) -> Result<(), String> {
    let path = trace_path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let line = serde_json::to_string(action).map_err(|e| e.to_string())?;
    use std::io::Write as _;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    writeln!(file, "{line}").map_err(|e| e.to_string())
}

/// Parse one JSONL line; malformed/blank lines are ignored (forward compat).
pub fn parse_line(line: &str) -> Option<AgentAction> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    serde_json::from_str(trimmed).ok()
}

/// Read all valid actions from a trace file (missing file = empty).
pub fn read_trace(path: &Path) -> Vec<AgentAction> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines().filter_map(parse_line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_trace_and_derives_semantic_tone() {
        let a = parse_line(r#"{"kind":"prop_change","target":"enemy1","detail":"speed 1 -> 2"}"#)
            .unwrap();
        assert_eq!(a.tone(), "change");
        assert_eq!(a.verb(), "attribute");
        assert_eq!(a.line(), "attribute / enemy1 / speed 1 -> 2");
        let click = parse_line(
            r#"{"kind":"window_click","window":"game","x":83,"y":114,"detail":"clicked"}"#,
        )
        .unwrap();
        assert_eq!(click.tone(), "new");
        assert_eq!(click.x, Some(83));
        let fail = parse_line(r#"{"kind":"test_fail","tone":"error"}"#).unwrap();
        assert_eq!(fail.tone(), "error");
        assert!(parse_line("{not json").is_none());
        assert!(parse_line("").is_none());
    }

    #[test]
    fn appends_and_reads_jsonl() {
        let dir = std::env::temp_dir().join(format!("genflust-agent-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        append_action(&dir, &AgentAction::new("select", "enemy1", "selected")).unwrap();
        append_action(
            &dir,
            &AgentAction::new("replay", "inputs.toon", "frame 120"),
        )
        .unwrap();
        let read = read_trace(&trace_path(&dir));
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].target, "enemy1");
        assert_eq!(read[1].tone(), "new");
        std::fs::remove_dir_all(&dir).ok();
    }
}
