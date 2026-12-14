//! Identidade determinística de código/assets para snapshot e hot reload
//! (§4.9/ENG-04-05): FNV-1a 64 sobre caminhos relativos ordenados + bytes.

use std::path::{Path, PathBuf};

pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// `(code_hash, assets_hash)` em hex 16; independente de SO (ordem estável).
pub fn project_hashes(root: &Path) -> (String, String) {
    let mut code_files = Vec::new();
    let main = root.join("main.luau");
    if main.is_file() {
        code_files.push(main);
    }
    collect_dir(root, &root.join("controllers"), &["luau"], &mut code_files);
    collect_dir(root, &root.join("scenes"), &["toml"], &mut code_files);
    let mut asset_files = Vec::new();
    collect_dir(
        root,
        &root.join("assets"),
        &["png", "toml"],
        &mut asset_files,
    );
    (
        hash_files(root, &code_files),
        hash_files(root, &asset_files),
    )
}

fn rel_key(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn hash_files(root: &Path, files: &[PathBuf]) -> String {
    let mut data = Vec::new();
    for path in files {
        data.extend_from_slice(rel_key(root, path).as_bytes());
        data.push(0);
        if let Ok(bytes) = std::fs::read(path) {
            data.extend_from_slice(&bytes);
        }
        data.push(0xff);
    }
    format!("{:016x}", fnv1a(&data))
}

fn collect_dir(root: &Path, dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(read) => read.flatten().map(|e| e.path()).collect(),
        Err(_) => return,
    };
    entries.sort_by_key(|p| rel_key(root, p));
    for entry in entries {
        if entry.is_dir() {
            collect_dir(root, &entry, exts, out);
        } else {
            let ext = entry.extension().and_then(|e| e.to_str()).unwrap_or("");
            if exts.contains(&ext) {
                out.push(entry);
            }
        }
    }
    out.sort_by_key(|p| rel_key(root, p));
}
