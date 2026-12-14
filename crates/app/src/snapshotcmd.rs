//! `engine snapshot save|restore <arquivo>` (§4.3/ENG-04-05).

use std::path::Path;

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
            project.save_snapshot(path)?;
            print!(
                "{}",
                fmt.format(
                    "snapshot",
                    &Value::table(
                        vec!["file".into(), "frame".into()],
                        vec![vec![
                            Value::s(path.display().to_string()),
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

fn usage() -> EngineError {
    EngineError::new(
        "E044",
        "snapshot exige save|restore e um arquivo",
        "use engine snapshot save out/snap.toml",
    )
    .at("cli", 0)
}
