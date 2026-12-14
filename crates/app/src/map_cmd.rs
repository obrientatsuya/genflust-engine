//! `engine map` (ENGINE_VISION2 §4.14): mapa do projeto, 1 linha por arquivo
//! (`path,lines,exports`) no lugar de ler os arquivos. Somente leitura.

use std::path::{Path, PathBuf};

use api::{EngineError, Formatter, Value};

const SKIP: &[&str] = &["out", "target", ".git", ".gitnexus", "node_modules"];

pub fn run(root: &Path, fmt: &dyn Formatter) -> Result<i32, EngineError> {
    let mut files = Vec::new();
    collect(root, &mut files);
    files.sort();
    let rows: Vec<Vec<Value>> = files
        .iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(path).ok()?;
            let rel = path
                .strip_prefix(root)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");
            let lines = text.lines().count();
            let exports = exports(path, &text);
            Some(vec![
                Value::s(rel),
                Value::i(lines as i64),
                Value::s(exports),
            ])
        })
        .collect();
    let table = Value::table(vec!["path".into(), "lines".into(), "exports".into()], rows);
    print!("{}", fmt.format("files", &table));
    Ok(0)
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
            .unwrap_or_default()
            .to_string();
        if path.is_dir() {
            if !SKIP.contains(&name.as_str()) {
                collect(&path, out);
            }
            continue;
        }
        if !is_text(&path) {
            continue;
        }
        if std::fs::metadata(&path)
            .map(|m| m.len() <= 2 * 1024 * 1024)
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
}

fn is_text(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("luau" | "toml" | "md" | "txt" | "json" | "jsonl")
    )
}

fn exports(path: &Path, text: &str) -> String {
    match path.extension().and_then(|e| e.to_str()) {
        Some("luau") => luau_exports(text),
        Some("toml") => toml_exports(text),
        Some("md" | "txt") => text
            .lines()
            .find_map(|line| line.strip_prefix("# ").map(str::trim))
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    }
}

fn luau_exports(text: &str) -> String {
    let mut names = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with("--") {
            continue;
        }
        let rest = line
            .strip_prefix("local function ")
            .or_else(|| line.strip_prefix("function "));
        if let Some(rest) = rest {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.' || *c == ':')
                .collect();
            if !name.is_empty() && !names.iter().any(|n| n == &name) {
                names.push(name);
            }
        }
    }
    names.join(" ")
}

fn toml_exports(text: &str) -> String {
    let mut keys = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') || line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some((key, _)) = line.split_once('=') {
            let key = key.trim();
            if !key.is_empty() && !keys.iter().any(|k| k == key) {
                keys.push(key.to_string());
            }
        }
    }
    keys.join(" ")
}
