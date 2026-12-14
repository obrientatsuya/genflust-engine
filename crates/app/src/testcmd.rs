//! `engine test`: expectativas por frame em execução headless.
//!
//! A linguagem é declarativa (sem eval); a falha devolve
//! `test/frame/expected/actual` e pode salvar o screenshot do frame.

use std::path::{Path, PathBuf};

use api::{EngineError, Formatter, Value};

use crate::Project;
use crate::expect::Expect;

#[derive(Debug)]
pub struct Failure {
    pub test: String,
    pub frame: u64,
    pub expected: String,
    pub actual: String,
    pub screenshot: Option<String>,
}

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    specs: &[String],
    frames: u64,
    out: &Path,
) -> Result<i32, EngineError> {
    let failures = collect(root, specs, frames, Some(out))?;
    let total = if specs.is_empty() {
        scenario_count(root)
    } else {
        specs.len() as u64
    };
    let passed = total.saturating_sub(failures.len() as u64);
    let _ = crate::journal::record_test(root, passed, total, &failures);
    if !failures.is_empty() {
        let errors: Vec<EngineError> = failures
            .iter()
            .map(|f| {
                EngineError::new(
                    "TEST",
                    format!("{}: expected {} actual {}", f.test, f.expected, f.actual),
                    "ajuste comportamento ou expectativa",
                )
            })
            .collect();
        crate::telemetry::record_error(root, &errors);
    }
    if failures.is_empty() {
        println!("test: ok");
        return Ok(0);
    }
    print_failures(&failures, fmt);
    Ok(1)
}

pub fn collect(
    root: &Path,
    specs: &[String],
    frames: u64,
    out: Option<&Path>,
) -> Result<Vec<Failure>, EngineError> {
    if specs.is_empty() {
        return scenarios(root, frames, out);
    }
    let expects = crate::expect::parse_all(specs)?;
    let max_frame = expects
        .iter()
        .map(|e| e.frame)
        .chain(std::iter::once(frames))
        .max()
        .unwrap_or(1)
        .max(1);
    let mut project = Project::build(root, core::DEFAULT_SEED)?;
    let mut failures = Vec::new();
    for _ in 0..max_frame {
        project.run_frames(1)?;
        let tick = project.clock.frame;
        for expect in &expects {
            let frame = if expect.frame == 0 {
                max_frame
            } else {
                expect.frame
            };
            if frame != tick {
                continue;
            }
            let world = project.world.lock().expect("poisoned");
            if let Some(actual) = expect.check(&world, tick) {
                drop(world);
                failures.push(Failure {
                    test: expect.raw.clone(),
                    frame,
                    expected: expected_text(expect),
                    actual,
                    screenshot: out.and_then(|path| save(&project, path, frame)),
                });
            }
        }
    }
    Ok(failures)
}

/// Total de testes do projeto: cenários em `tests/*.luau` ou 1 smoke.
pub fn scenario_count(root: &Path) -> u64 {
    let dir = root.join("tests");
    let count = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().extension().is_some_and(|ext| ext == "luau"))
                .count() as u64
        })
        .unwrap_or(0);
    count.max(1)
}

/// Cenários `tests/*.luau`: cada arquivo roda em um projeto/sandbox novo.
fn scenarios(root: &Path, frames: u64, out: Option<&Path>) -> Result<Vec<Failure>, EngineError> {
    let dir = root.join("tests");
    if !dir.is_dir() {
        return smoke(root, frames, out);
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map_err(|e| {
            EngineError::new(
                "E120",
                format!("não consegui ler {}: {e}", dir.display()),
                "verifique permissões de tests/",
            )
        })?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "luau"))
        .collect();
    files.sort();
    if files.is_empty() {
        return smoke(root, frames, out);
    }
    let mut failures = Vec::new();
    for file in files {
        let mut project = Project::build(root, core::DEFAULT_SEED)?;
        match project.run_scenario(&file, frames.max(1)) {
            Ok(()) => {}
            Err(e) => failures.push(Failure {
                test: file
                    .strip_prefix(root)
                    .unwrap_or(&file)
                    .display()
                    .to_string(),
                frame: project.clock.frame,
                expected: "scenario ok".into(),
                actual: format!("{}: {}", e.code, e.msg),
                screenshot: out.and_then(|path| save(&project, path, project.clock.frame)),
            }),
        }
    }
    Ok(failures)
}

fn smoke(root: &Path, frames: u64, out: Option<&Path>) -> Result<Vec<Failure>, EngineError> {
    let mut project = Project::build(root, core::DEFAULT_SEED)?;
    match project.run_frames(frames.max(1)) {
        Ok(()) => Ok(Vec::new()),
        Err(e) => {
            let frame = project.clock.frame;
            Ok(vec![Failure {
                test: "smoke".into(),
                frame,
                expected: "run ok".into(),
                actual: format!("{}: {}", e.code, e.msg),
                screenshot: out.and_then(|path| save(&project, path, frame)),
            }])
        }
    }
}

fn save(project: &Project, out: &Path, frame: u64) -> Option<String> {
    let path = out.with_file_name(format!("fail-{frame}.png"));
    project
        .save_png(&path)
        .ok()
        .map(|_| path.display().to_string())
}

fn expected_text(expect: &Expect) -> String {
    format!("{:?} {:?}", expect.path, expect.expected)
}

pub fn print_failures(failures: &[Failure], fmt: &dyn Formatter) {
    let rows: Vec<Vec<Value>> = failures
        .iter()
        .map(|f| {
            vec![
                Value::s(&f.test),
                Value::i(f.frame as i64),
                Value::s(&f.expected),
                Value::s(&f.actual),
                Value::s(f.screenshot.clone().unwrap_or_default()),
            ]
        })
        .collect();
    let table = Value::table(
        vec![
            "test".into(),
            "frame".into(),
            "expected".into(),
            "actual".into(),
            "shot".into(),
        ],
        rows,
    );
    eprint!("{}", fmt.format("failed", &table));
}
