//! `engine eval "<luau>"` (§4.4/ENG-04-04): executa em VM sandbox no estado
//! atual (após `load`/frames opcionais), em fronteira de tick; em erro o
//! snapshot anterior é restaurado.

use std::path::Path;

use api::{EngineError, Formatter, Value};

use crate::Project;

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    code: Option<&str>,
    seed: u64,
    frames: u64,
    frames_set: bool,
) -> Result<i32, EngineError> {
    let code = code.ok_or_else(|| {
        EngineError::new(
            "E054",
            "eval exige código Luau",
            "use engine eval \"return 1 + 1\"",
        )
    })?;
    let mut project = Project::build(root, seed)?;
    project.run_frames(if frames_set { frames } else { 0 })?;
    let value = project.eval(code)?;
    let out = Value::map(vec![
        ("frame".into(), Value::i(project.clock.frame as i64)),
        ("result".into(), value),
    ]);
    print!("{}", fmt.format("eval", &out));
    Ok(0)
}
