//! `engine rewind <frames>` (§4.13/ENG-04-06): roda o projeto com buffer de
//! checkpoints/inputs, volta N frames via snapshot + replay determinístico e
//! informa hash/frame alvo; ramificação invalida o futuro.

use std::path::Path;

use api::{EngineError, Formatter, Value};
use input::InputEvent;

use crate::Project;
use cli::EngineConfig;

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    back: u64,
    seed: u64,
    frames: u64,
    frames_set: bool,
    out: Option<&Path>,
) -> Result<i32, EngineError> {
    let config = EngineConfig::load(root)?;
    let transcript_path = root.join("out").join("inputs.toon");
    let transcript = if transcript_path.is_file() {
        Some(crate::replay_format::load(&transcript_path)?)
    } else {
        None
    };
    let (run_seed, total, events) = match &transcript {
        Some(t) if !frames_set => (t.seed, t.frames, t.events.clone()),
        Some(t) => (seed, frames, t.events.clone()),
        None => (
            seed,
            if frames_set { frames } else { 60 },
            Vec::<InputEvent>::new(),
        ),
    };
    let mut project = Project::build(root, run_seed)?;
    project.start_rewind(config.rewind.every, config.rewind.max_checkpoints)?;
    let mut cursor = 0usize;
    for frame in 0..total {
        while cursor < events.len() && events[cursor].frame == frame {
            let event = &events[cursor];
            project.queue_input(&event.key, event.down);
            cursor += 1;
        }
        project.run_frames(1)?;
    }
    let report = project.rewind_back(back)?;
    if let Some(path) = out {
        project.save_snapshot(path)?;
    }
    let table = Value::table(
        vec![
            "from".into(),
            "to".into(),
            "hash".into(),
            "checkpoints".into(),
        ],
        vec![vec![
            Value::i(report.from as i64),
            Value::i(report.to as i64),
            Value::s(format!("{:016x}", report.hash)),
            Value::i(report.checkpoints as i64),
        ]],
    );
    print!("{}", fmt.format("rewind", &table));
    Ok(0)
}
