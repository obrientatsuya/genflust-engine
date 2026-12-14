//! Checkpoint Git automático isolado (§4.13/ENG-04-14): após `engine cycle`
//! ok, cria commit em `engine/auto` sem trocar branch nem tocar no index do
//! usuário; exclui artefatos/segredos; opt-out e diagnóstico claro.

use std::path::Path;
use std::process::Command;

use api::EngineError;

pub const BRANCH: &str = "engine/auto";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckpointOutcome {
    Committed {
        commit: String,
        branch: &'static str,
    },
    Skipped {
        reason: &'static str,
        detail: String,
    },
}

/// Política de arquivos do checkpoint: só fonte/assets do projeto.
const ALLOWED: &[&str] = &[
    "AGENTS.md",
    "ART_TODO.md",
    "assets",
    "controllers",
    "engine.toml",
    "invariants.toml",
    "llms.txt",
    "main.luau",
    "plugins",
    "scenes",
    "tests",
    "types",
];

pub fn checkpoint(root: &Path, config_enabled: bool) -> Result<CheckpointOutcome, EngineError> {
    if !config_enabled || opt_out_env() {
        return Ok(skip("opt_out", "checkpoint automático desativado"));
    }
    let git_root = match git(root, &["rev-parse", "--show-toplevel"]) {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout)
            .trim()
            .replace('\\', "/"),
        _ => return Ok(skip("no_git", "git indisponível ou fora de repositório")),
    };
    let root_norm = normalize_path(root);
    let git_canon = normalize_path(Path::new(&git_root));
    if !same_path(&root_norm, &git_canon) {
        return Ok(skip(
            "not_git_root",
            "projeto dentro de repositório maior; checkpoint isolado não se aplica",
        ));
    }
    let git_dir = match git(root, &["rev-parse", "--absolute-git-dir"]) {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        _ => return Ok(skip("no_git", "não consegui localizar .git")),
    };
    let git_dir = Path::new(&git_dir);
    for marker in [
        "MERGE_HEAD",
        "REBASE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
    ] {
        if git_dir.join(marker).exists() {
            return Ok(skip(
                "conflict",
                format!("operação Git em andamento ({marker})"),
            ));
        }
    }
    if branch_checked_out(root)? {
        return Ok(skip(
            "branch_busy",
            format!("branch {BRANCH} está em uso nesta worktree"),
        ));
    }
    let lock = git_dir.join("engine-auto.lock");
    if std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lock)
        .is_err()
    {
        return Ok(skip("branch_busy", "outro checkpoint está em andamento"));
    }
    let result = create_commit(root, git_dir, config_enabled);
    let _ = std::fs::remove_file(&lock);
    result
}

fn create_commit(
    root: &Path,
    git_dir: &Path,
    _enabled: bool,
) -> Result<CheckpointOutcome, EngineError> {
    let branch_tip = match git(
        root,
        &["rev-parse", "--verify", &format!("refs/heads/{BRANCH}")],
    ) {
        Ok(out) if out.status.success() => {
            Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
        }
        _ => None,
    };
    let parent = branch_tip.clone().or_else(|| {
        git(root, &["rev-parse", "--verify", "HEAD"])
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
    });
    let index = git_dir.join(format!("engine-auto-index-{}", std::process::id()));
    let _ = std::fs::remove_file(&index);
    if let Some(parent) = &parent {
        run_git_index(root, &index, &["read-tree", parent])?;
    } else {
        run_git_index(root, &index, &["read-tree", "--empty"])?;
    }
    let mut paths: Vec<&str> = Vec::new();
    for candidate in ALLOWED {
        if root.join(candidate).exists() {
            paths.push(candidate);
        }
    }
    if paths.is_empty() {
        let _ = std::fs::remove_file(&index);
        return Ok(skip(
            "no_changes",
            "nenhum arquivo permitido para checkpoint",
        ));
    }
    let mut args = vec!["add", "-A", "--"];
    args.extend(paths.iter().copied());
    if let Err(err) = run_git_index(root, &index, &args) {
        let _ = std::fs::remove_file(&index);
        return Ok(skip("git_busy", err.msg));
    }
    let tree = match git_index(root, &index, &["write-tree"]) {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        _ => {
            let _ = std::fs::remove_file(&index);
            return Ok(skip("no_changes", "nada para versionar"));
        }
    };
    let _ = std::fs::remove_file(&index);
    let parent_tree = parent.as_ref().and_then(|p| {
        git(root, &["rev-parse", &format!("{p}^{{tree}}")])
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    });
    if branch_tip.is_some() && parent_tree.as_deref() == Some(tree.as_str()) {
        return Ok(skip("no_changes", "árvore idêntica ao último checkpoint"));
    }
    let message = format!(
        "engine: cycle ok\n\ncheckpoint automático em {BRANCH}; código {}\n",
        crate::fingerprint::project_hashes(root).0
    );
    let mut commit_args = vec!["commit-tree", tree.as_str(), "-m", message.as_str()];
    let parent_arg = parent.clone();
    if let Some(p) = &parent_arg {
        commit_args.push("-p");
        commit_args.push(p.as_str());
    }
    let commit = match git(root, &commit_args) {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Ok(out) => {
            return Ok(skip(
                "conflict",
                format!(
                    "git commit-tree falhou: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            ));
        }
        Err(e) => return Ok(skip("conflict", e.msg)),
    };
    let mut update = vec![
        "update-ref".to_string(),
        format!("refs/heads/{BRANCH}"),
        commit.clone(),
    ];
    if let Some(old) = &branch_tip {
        update.push(old.clone());
    }
    let update_refs: Vec<&str> = update.iter().map(String::as_str).collect();
    match git(root, &update_refs) {
        Ok(out) if out.status.success() => Ok(CheckpointOutcome::Committed {
            commit,
            branch: BRANCH,
        }),
        Ok(_) => Ok(skip(
            "conflict",
            format!("branch {BRANCH} mudou durante o checkpoint"),
        )),
        Err(e) => Ok(skip("conflict", e.msg)),
    }
}

fn branch_checked_out(root: &Path) -> Result<bool, EngineError> {
    let Ok(out) = git(root, &["symbolic-ref", "-q", "HEAD"]) else {
        return Ok(false);
    };
    let head = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok(head == format!("refs/heads/{BRANCH}"))
}

fn opt_out_env() -> bool {
    std::env::var("ENGINE_AUTO_CHECKPOINT")
        .map(|v| {
            matches!(
                v.to_ascii_lowercase().as_str(),
                "0" | "off" | "false" | "no"
            )
        })
        .unwrap_or(false)
}

fn skip(reason: &'static str, detail: impl Into<String>) -> CheckpointOutcome {
    let detail = detail.into();
    if std::env::var_os("ENGINE_CHECKPOINT_DEBUG").is_some() {
        eprintln!("checkpoint-debug: {reason}: {detail}");
    }
    CheckpointOutcome::Skipped { reason, detail }
}

fn normalize_path(path: &Path) -> String {
    let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let text = canon.to_string_lossy().replace('\\', "/");
    text.strip_prefix("//?/").unwrap_or(&text).to_string()
}

fn same_path(a: &str, b: &str) -> bool {
    if cfg!(windows) {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

fn git(root: &Path, args: &[&str]) -> Result<std::process::Output, EngineError> {
    Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map_err(|e| {
            EngineError::new(
                "E139",
                format!("não consegui rodar git: {e}"),
                "instale git ou desative o checkpoint",
            )
        })
}

fn git_index(
    root: &Path,
    index: &Path,
    args: &[&str],
) -> Result<std::process::Output, EngineError> {
    Command::new("git")
        .current_dir(root)
        .env("GIT_INDEX_FILE", index)
        .args(args)
        .output()
        .map_err(|e| {
            EngineError::new(
                "E139",
                format!("não consegui rodar git: {e}"),
                "instale git ou desative o checkpoint",
            )
        })
}

fn run_git_index(root: &Path, index: &Path, args: &[&str]) -> Result<(), EngineError> {
    let out = git_index(root, index, args)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(EngineError::new(
            "E139",
            format!(
                "git {} falhou: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            ),
            "confira o estado do repositório Git",
        ))
    }
}
