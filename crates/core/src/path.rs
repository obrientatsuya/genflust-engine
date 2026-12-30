//! Contenção de caminhos relativos dentro da raiz do projeto (§4.4 sandbox).
//!
//! Uma única regra canônica para CLI, plugins e loaders: `rel` só pode ter
//! componentes `Normal`/`.`; qualquer `..`, absoluto, raiz (`\Windows`) ou
//! prefixo de drive (`C:foo`) é recusado com E023. No Windows `is_absolute()`
//! sozinho não pega `\x` (RootDir) nem `C:x` (Prefix).

use std::path::{Component, Path, PathBuf};

use api::EngineError;

/// `true` se `rel` é um caminho relativo estrito, sem escapar da raiz.
pub fn is_contained(rel: &str) -> bool {
    !rel.is_empty()
        && !Path::new(rel).is_absolute()
        && Path::new(rel)
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn outside(rel: &str) -> EngineError {
    EngineError::new(
        "E023",
        format!("caminho fora do projeto: {rel}"),
        "use caminhos relativos dentro da pasta do projeto (sem .. nem absoluto)",
    )
}

/// Junta `rel` à raiz recusando qualquer escape léxico e, quando ambos
/// existem, symlink que aponte para fora da raiz canonicalizada.
pub fn contained_join(root: &Path, rel: &str) -> Result<PathBuf, EngineError> {
    if !is_contained(rel) {
        return Err(outside(rel));
    }
    let candidate = root.join(rel);
    if let (Ok(root_canon), Ok(cand_canon)) = (root.canonicalize(), candidate.canonicalize())
        && !cand_canon.starts_with(&root_canon)
    {
        return Err(outside(rel));
    }
    Ok(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("genflust-path-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub/ok.txt"), "ok").unwrap();
        dir
    }

    #[test]
    fn rejects_parentdir_and_absolute() {
        let root = scratch("esc");
        assert!(contained_join(&root, "../fora.toml").is_err());
        assert!(contained_join(&root, "sub/../../fora.toml").is_err());
        assert!(contained_join(&root, "/etc/passwd").is_err());
        assert!(contained_join(&root, "").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn accepts_relative_inside_root() {
        let root = scratch("ok");
        let path = contained_join(&root, "sub/ok.txt").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "ok");
        assert!(contained_join(&root, "./sub/ok.txt").is_ok());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn rejects_windows_root_relative_and_drive_prefix() {
        let root = scratch("win");
        assert!(contained_join(&root, "\\Windows\\win.ini").is_err());
        assert!(contained_join(&root, "C:foo").is_err());
        assert!(contained_join(&root, "\\\\server\\share\\x").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
