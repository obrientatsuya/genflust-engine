//! Impressão digital de arquivos do projeto para `status`/`resume`/`map`
//! (ENGINE_VISION2 §4.14): detecta alterações desde o último comando.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use api::EngineError;

const FILES_FILE: &str = "out/session_files.json";

pub(super) fn pending_changes(root: &Path) -> Result<Vec<String>, EngineError> {
    let current = fingerprint_files(root);
    let baseline_path = root.join(FILES_FILE);
    let previous: BTreeMap<String, u64> = match std::fs::read_to_string(&baseline_path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => BTreeMap::new(),
    };
    let mut changed = Vec::new();
    for (path, hash) in &current {
        if previous.get(path) != Some(hash) {
            changed.push(path.clone());
        }
    }
    for path in previous.keys() {
        if !current.contains_key(path) {
            changed.push(path.clone());
        }
    }
    changed.sort();
    changed.dedup();
    Ok(changed)
}

pub(super) fn save_baseline(root: &Path) -> Result<(), EngineError> {
    let current = fingerprint_files(root);
    let path = root.join(FILES_FILE);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| io_err("criar out/", parent, e))?;
    }
    let text = serde_json::to_string(&current).unwrap_or_else(|_| "{}".into());
    std::fs::write(&path, text).map_err(|e| io_err("gravar baseline", &path, e))
}

fn fingerprint_files(root: &Path) -> BTreeMap<String, u64> {
    let mut files = BTreeMap::new();
    let mut paths = Vec::new();
    collect(root, &mut paths);
    paths.sort();
    for path in paths {
        if let Ok(bytes) = std::fs::read(&path) {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            files.insert(rel, fnv1a(&bytes));
        }
    }
    files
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
            if matches!(
                name.as_str(),
                "out" | "target" | ".git" | ".gitnexus" | "node_modules"
            ) {
                continue;
            }
            collect(&path, out);
        } else {
            out.push(path);
        }
    }
}

pub(super) fn io_err(context: &str, path: &Path, error: std::io::Error) -> EngineError {
    EngineError::new(
        "E142",
        format!("{context} {}: {error}", path.display()),
        "verifique permissões de out/ e rode novamente",
    )
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
