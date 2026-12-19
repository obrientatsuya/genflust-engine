//! Backlog.md/checklist parser and kanban column normalization (ENG-05-12).
use std::path::{Path, PathBuf};
pub(super) struct Card {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) column: &'static str,
    pub(super) status: String,
    pub(super) source: String,
    pub(super) last: String,
}

pub(super) const COLUMNS: [&str; 3] = ["todo", "doing", "done"];

pub(super) fn collect(root: &Path) -> Vec<Card> {
    let mut cards = backlog_tasks(root);
    if cards.is_empty() {
        cards = checklist(root);
    }
    if cards.is_empty() {
        cards = current_task_card(root);
    }
    let events = crate::journal::read(root).unwrap_or_default();
    for card in &mut cards {
        if let Some(event) = events
            .iter()
            .rev()
            .find(|e| !e.task.is_empty() && (e.task == card.title || e.task == card.id))
        {
            card.last = format!("{} {}", event.kind, if event.ok { "ok" } else { "fail" });
        }
    }
    cards.sort_by(|a, b| {
        let ca = COLUMNS.iter().position(|c| *c == a.column).unwrap_or(9);
        let cb = COLUMNS.iter().position(|c| *c == b.column).unwrap_or(9);
        ca.cmp(&cb)
            .then_with(|| a.id.cmp(&b.id))
            .then_with(|| a.title.cmp(&b.title))
    });
    cards
}

fn backlog_tasks(root: &Path) -> Vec<Card> {
    let dir = root.join("backlog/tasks");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("md"))
        .collect();
    paths.sort();
    paths
        .iter()
        .filter_map(|p| parse_task_file(root, p))
        .collect()
}

fn parse_task_file(root: &Path, path: &Path) -> Option<Card> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut id = String::new();
    let mut title = String::new();
    let mut status = "todo".to_string();
    let mut meta = false;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if idx == 0 && trimmed == "---" {
            meta = true;
            continue;
        }
        if meta {
            if trimmed == "---" {
                break;
            }
            if let Some((key, value)) = trimmed.split_once(':') {
                let value = value
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_string();
                match key.trim() {
                    "id" => id = value,
                    "title" => title = value,
                    "status" => status = value,
                    _ => {}
                }
            }
        }
    }
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("task");
    if id.is_empty() {
        id = stem
            .split_whitespace()
            .next()
            .unwrap_or("task")
            .trim_start_matches("task-")
            .to_string();
        if id.is_empty() {
            id = stem.to_string();
        }
    }
    if title.is_empty() {
        title = stem
            .split_once(" - ")
            .map(|(_, rest)| rest.to_string())
            .unwrap_or_else(|| stem.to_string());
    }
    let source = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    Some(Card {
        id,
        title,
        column: normalize_column(&status),
        status,
        source,
        last: "-".into(),
    })
}

fn checklist(root: &Path) -> Vec<Card> {
    for rel in ["BACKLOG.md", "TASKS.md"] {
        let path = root.join(rel);
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let mut cards = Vec::new();
        let mut section = "todo".to_string();
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(heading) = trimmed.strip_prefix('#') {
                let lower = heading.to_ascii_lowercase();
                if lower.contains("doing")
                    || lower.contains("progress")
                    || lower.contains("andamento")
                {
                    section = "doing".into();
                } else if lower.contains("done")
                    || lower.contains("feito")
                    || lower.contains("conclu")
                {
                    section = "done".into();
                } else if lower.contains("todo")
                    || lower.contains("backlog")
                    || lower.contains("fazer")
                {
                    section = "todo".into();
                }
                continue;
            }
            let (mark, rest) = if let Some(rest) = trimmed.strip_prefix("- [ ]") {
                ("todo", rest)
            } else if let Some(rest) = trimmed
                .strip_prefix("- [x]")
                .or_else(|| trimmed.strip_prefix("- [X]"))
            {
                ("done", rest)
            } else {
                continue;
            };
            let title = rest.trim().trim_start_matches('-').trim().to_string();
            if title.is_empty() {
                continue;
            }
            let status = if mark == "done" {
                "done"
            } else {
                section.as_str()
            };
            cards.push(Card {
                id: format!("T{}", cards.len() + 1),
                title,
                column: normalize_column(status),
                status: status.to_string(),
                source: rel.to_string(),
                last: "-".into(),
            });
        }
        if !cards.is_empty() {
            return cards;
        }
    }
    Vec::new()
}

fn current_task_card(root: &Path) -> Vec<Card> {
    let title = crate::journal::current_task(root);
    if title.trim().is_empty() {
        return Vec::new();
    }
    vec![Card {
        id: "current".into(),
        title,
        column: "doing",
        status: "doing".into(),
        source: "engine.toml/TASK.md".into(),
        last: "-".into(),
    }]
}

fn normalize_column(status: &str) -> &'static str {
    let lower = status.trim().to_ascii_lowercase();
    if lower.contains("done")
        || lower.contains("complete")
        || lower.contains("conclu")
        || lower.contains("feito")
    {
        "done"
    } else if lower.contains("progress")
        || lower.contains("doing")
        || lower.contains("wip")
        || lower.contains("andamento")
    {
        "doing"
    } else {
        "todo"
    }
}
