//! Live View event ingestion: explicit `out/live-events.jsonl` trace,
//! automatic project file diffs and `out/session.jsonl` engine results.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use live::agent::{self, AgentAction};

#[path = "live_feed_scan.rs"]
mod scan;

use scan::{action_from_journal, scan_files};

#[derive(Debug, Clone)]
struct FileSnap {
    hash: u64,
    text: Option<String>,
}

pub struct LiveFeed {
    root: PathBuf,
    trace_offset: u64,
    journal_lines: usize,
    files: BTreeMap<String, FileSnap>,
}

impl LiveFeed {
    pub fn new(root: &Path) -> Self {
        let files = scan_files(root);
        Self {
            root: root.to_path_buf(),
            trace_offset: 0,
            journal_lines: 0,
            files,
        }
    }

    /// Poll all sources in deterministic order: explicit trace, file diffs,
    /// session journal results.
    pub fn poll(&mut self) -> Vec<AgentAction> {
        let mut actions = self.poll_trace();
        actions.extend(self.poll_files());
        actions.extend(self.poll_journal());
        actions
    }

    fn poll_trace(&mut self) -> Vec<AgentAction> {
        let path = agent::trace_path(&self.root);
        let Ok(bytes) = std::fs::read(&path) else {
            return Vec::new();
        };
        let len = bytes.len() as u64;
        if len < self.trace_offset {
            self.trace_offset = 0;
        }
        if len == self.trace_offset {
            return Vec::new();
        }
        let slice = &bytes[self.trace_offset as usize..];
        let Some(last_nl) = slice.iter().rposition(|b| *b == b'\n') else {
            return Vec::new();
        };
        let complete = &slice[..=last_nl];
        self.trace_offset += complete.len() as u64;
        let Ok(text) = std::str::from_utf8(complete) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for line in text.lines() {
            if let Some(action) = agent::parse_line(line) {
                out.push(action);
            }
        }
        out
    }

    fn poll_files(&mut self) -> Vec<AgentAction> {
        let current = scan_files(&self.root);
        let mut actions = Vec::new();
        let mut removed: Vec<String> = self
            .files
            .keys()
            .filter(|k| !current.contains_key(*k))
            .cloned()
            .collect();
        removed.sort();
        for rel in removed {
            actions.push(crate::live_diff::file_action(&rel, false, true));
            self.files.remove(&rel);
        }
        for (rel, snap) in &current {
            match self.files.get(rel) {
                None => {
                    actions.push(crate::live_diff::file_action(rel, true, false));
                }
                Some(old) if old.hash != snap.hash => {
                    let mut produced = Vec::new();
                    if rel.starts_with("scenes/")
                        && rel.ends_with(".toml")
                        && let (Some(a), Some(b)) = (&old.text, &snap.text)
                    {
                        produced = crate::live_diff::diff_scene(a, b);
                    }
                    if produced.is_empty() {
                        produced.push(crate::live_diff::file_action(rel, false, false));
                    }
                    actions.extend(produced);
                }
                _ => {}
            }
        }
        self.files = current;
        actions
    }

    fn poll_journal(&mut self) -> Vec<AgentAction> {
        let path = self.root.join("out/session.jsonl");
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Vec::new();
        };
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        if lines.len() < self.journal_lines {
            self.journal_lines = 0;
        }
        let mut out = Vec::new();
        for line in lines.iter().skip(self.journal_lines) {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(line)
                && let Some(action) = action_from_journal(&value)
            {
                out.push(action);
            }
        }
        self.journal_lines = lines.len();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "genflust-live-feed-{}-{name}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn polls_trace_files_and_journal_in_order() {
        let dir = scratch("all");
        std::fs::create_dir_all(dir.join("scenes")).unwrap();
        std::fs::create_dir_all(dir.join("tests")).unwrap();
        std::fs::create_dir_all(dir.join("out")).unwrap();
        std::fs::write(
            dir.join("engine.toml"),
            "name = \"demo\"\nscene = \"scenes/main.toml\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("scenes/main.toml"),
            "schema = 1\nname = \"main\"\n[[entities]]\nkey = \"enemy1\"\npreset = \"enemy\"\n[entities.components.props]\nspeed = 1\n",
        )
        .unwrap();
        let mut feed = LiveFeed::new(&dir);
        assert!(feed.poll().is_empty(), "initial scan is baseline");

        // Explicit trace action.
        agent::append_action(
            &dir,
            &AgentAction {
                kind: "window_click".into(),
                window: "game".into(),
                x: Some(83),
                y: Some(114),
                ..AgentAction::default()
            },
        )
        .unwrap();
        // Scene edit + new test + journal.
        std::fs::write(
            dir.join("scenes/main.toml"),
            "schema = 1\nname = \"main\"\n[[entities]]\nkey = \"enemy1\"\npreset = \"enemy\"\n[entities.components.collider]\nw = 12\nh = 12\n[entities.components.props]\nspeed = 3\n",
        )
        .unwrap();
        std::fs::write(dir.join("tests/speed.luau"), "function test() end\n").unwrap();
        std::fs::write(
            dir.join("out/session.jsonl"),
            "{\"kind\":\"cycle\",\"ok\":true,\"errors\":0,\"tests_passed\":6,\"tests_total\":6,\"task\":\"bomberman\"}\n",
        )
        .unwrap();
        let actions = feed.poll();
        assert!(
            actions
                .iter()
                .any(|a| a.kind == "window_click" && a.x == Some(83))
        );
        assert!(
            actions
                .iter()
                .any(|a| a.kind == "prop_change" && a.detail == "speed 1 -> 3")
        );
        assert!(
            actions
                .iter()
                .any(|a| a.kind == "component_add" && a.detail.contains("collider"))
        );
        assert!(
            actions
                .iter()
                .any(|a| a.kind == "test_add" && a.target == "tests/speed.luau")
        );
        assert!(
            actions
                .iter()
                .any(|a| a.kind == "cycle_ok" && a.target == "bomberman")
        );
        assert!(feed.poll().is_empty(), "no duplicates on next poll");
        // Journal append only.
        std::fs::write(
            dir.join("out/session.jsonl"),
            "{\"kind\":\"cycle\",\"ok\":true,\"errors\":0,\"tests_passed\":6,\"tests_total\":6,\"task\":\"bomberman\"}\n{\"kind\":\"test\",\"ok\":false,\"errors\":1,\"tests_passed\":5,\"tests_total\":6,\"failures\":[{\"file\":\"tests/speed.luau\",\"msg\":\"expected 3 actual 1\"}]}\n",
        )
        .unwrap();
        let again = feed.poll();
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].kind, "test_fail");
        assert!(again[0].detail.contains("tests/speed.luau"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
