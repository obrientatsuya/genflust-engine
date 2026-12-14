//! `engine snapshot save|restore <arquivo|diretório>` (§4.3/ENG-04-05):
//! save atômico com checksum/identidade; diretório aplica retenção `keep`.

use std::path::{Path, PathBuf};

use api::{EngineError, Formatter, Value};

use crate::Project;

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    action: Option<&str>,
    path: Option<&Path>,
    frames: u64,
    frames_set: bool,
) -> Result<i32, EngineError> {
    let action = action.ok_or_else(usage)?;
    let path = path.ok_or_else(usage)?;
    let mut project = Project::build(root, core::DEFAULT_SEED)?;
    match action {
        "save" => {
            project.run_frames(if frames_set { frames } else { 0 })?;
            let saved = if path.extension().is_some() {
                project.save_snapshot(path)?;
                path.to_path_buf()
            } else {
                let keep = cli::EngineConfig::load(root)
                    .map(|c| c.snapshot.keep)
                    .unwrap_or(5)
                    .max(1);
                save_with_retention(&project, path, keep)?
            };
            print!(
                "{}",
                fmt.format(
                    "snapshot",
                    &Value::table(
                        vec!["file".into(), "frame".into()],
                        vec![vec![
                            Value::s(saved.display().to_string()),
                            Value::i(project.clock.frame as i64),
                        ]],
                    )
                )
            );
            Ok(0)
        }
        "restore" => {
            project.restore_file(path)?;
            if frames_set {
                project.run_frames(frames)?;
            }
            print!(
                "{}",
                fmt.format(
                    "snapshot",
                    &Value::table(
                        vec!["file".into(), "frame".into(), "hash".into()],
                        vec![vec![
                            Value::s(path.display().to_string()),
                            Value::i(project.clock.frame as i64),
                            Value::s(format!("{:016x}", project.frame_hash)),
                        ]],
                    )
                )
            );
            Ok(0)
        }
        other => Err(EngineError::new(
            "E044",
            format!("ação de snapshot inválida: {other}"),
            "use engine snapshot save <arquivo> ou engine snapshot restore <arquivo>",
        )
        .at("cli", 0)),
    }
}

/// Salva `snap-NNNNNN.toml` no diretório e remove os mais antigos além de
/// `keep` (ordem determinística por nome; nunca deixa arquivo parcial).
fn save_with_retention(project: &Project, dir: &Path, keep: usize) -> Result<PathBuf, EngineError> {
    std::fs::create_dir_all(dir).map_err(|e| {
        EngineError::new(
            "E042",
            format!("não consegui criar {}: {e}", dir.display()),
            "verifique permissões do diretório de snapshots",
        )
    })?;
    let mut existing: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| {
            EngineError::new(
                "E042",
                format!("não consegui ler {}: {e}", dir.display()),
                "verifique permissões do diretório de snapshots",
            )
        })?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("snap-") && n.ends_with(".toml"))
        })
        .collect();
    existing.sort();
    let next = existing
        .iter()
        .filter_map(|p| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_prefix("snap-"))
                .and_then(|s| s.parse::<u64>().ok())
        })
        .max()
        .unwrap_or(0)
        + 1;
    let target = dir.join(format!("snap-{next:06}.toml"));
    project.save_snapshot(&target)?;
    existing.push(target.clone());
    existing.sort();
    if existing.len() > keep {
        let remove = existing.len() - keep;
        for old in existing.into_iter().take(remove) {
            if old != target {
                std::fs::remove_file(&old).ok();
            }
        }
    }
    Ok(target)
}

fn usage() -> EngineError {
    EngineError::new(
        "E044",
        "snapshot exige save|restore e um arquivo",
        "use engine snapshot save out/snap.toml",
    )
    .at("cli", 0)
}
