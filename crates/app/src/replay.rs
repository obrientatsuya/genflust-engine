//! Replay determinístico (ENG-02-07): aplica `inputs.toon` tick a tick,
//! reutilizando a seed do transcript, e compara o hash final.

use std::path::Path;

use api::{EngineError, Formatter, Value};

use crate::Project;
use crate::replay_format::load;

/// Executa `engine replay <inputs.toon>`.
pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    path: Option<&Path>,
    seed_override: Option<u64>,
    frames_override: Option<u64>,
) -> Result<i32, EngineError> {
    let path = path.ok_or_else(|| {
        EngineError::new(
            "E108",
            "engine replay exige o arquivo inputs.toon",
            "use engine replay out/inputs.toon (gere com engine run --record)",
        )
    })?;
    let transcript = load(path)?;
    if let Some(seed) = seed_override
        && seed != transcript.seed
    {
        return Err(EngineError::new(
            "E108",
            format!(
                "seed divergente: transcript={} pedido={seed}",
                transcript.seed
            ),
            "use a mesma seed do transcript ou remova --seed",
        )
        .at(path.display().to_string(), 0));
    }
    if let Some(frames) = frames_override
        && frames != transcript.frames
    {
        return Err(EngineError::new(
            "E108",
            format!(
                "frames divergentes: transcript={} pedido={frames}",
                transcript.frames
            ),
            "o transcript define o número de frames; remova --frames",
        )
        .at(path.display().to_string(), 0));
    }

    let mut project = Project::build(root, transcript.seed)?;
    let mut cursor = 0usize;
    for frame in 0..transcript.frames {
        while cursor < transcript.events.len() && transcript.events[cursor].frame == frame {
            let event = &transcript.events[cursor];
            project.queue_input(&event.key, event.down);
            cursor += 1;
        }
        project.run_frames(1)?;
    }

    let actual = project.frame_hash;
    if let Some(expected) = transcript.hash
        && expected != actual
    {
        return Err(EngineError::new(
            "E109",
            format!("hash divergente: esperado {expected:016x}, obtido {actual:016x}"),
            "confira seed, assets, versão do código e o transcript",
        )
        .at(path.display().to_string(), 0));
    }

    let table = Value::table(
        vec!["frames".into(), "hash".into()],
        vec![vec![
            Value::s(transcript.frames.to_string()),
            Value::s(format!("{actual:016x}")),
        ]],
    );
    print!("{}", fmt.format("replay", &table));
    Ok(0)
}
