//! Playtest automatizado (§4.3/ENG-04-08): inputs determinísticos e detecção
//! de crash/NaN/vazamento/softlock/timeout com repro em `out/playtest.toon`.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use crate::Project;
use api::{EngineError, Formatter, Value};
use cli::EngineConfig;
use core::Rng;
use ecs::PropValue;
use input::InputEvent;

pub struct PlaytestResult {
    pub frames: u64,
    pub seed: u64,
    pub inputs: usize,
    pub entities: usize,
    pub hash: u64,
    pub symptoms: Vec<Symptom>,
    pub repro: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symptom {
    pub kind: String,
    pub frame: u64,
    pub detail: String,
}

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    seed: u64,
    frames: u64,
    timeout_ms: Option<u64>,
) -> Result<i32, EngineError> {
    let result = execute(root, seed, frames, timeout_ms)?;
    if result.symptoms.is_empty() {
        let table = Value::table(
            vec![
                "frames".into(),
                "seed".into(),
                "inputs".into(),
                "entities".into(),
                "hash".into(),
            ],
            vec![vec![
                Value::i(result.frames as i64),
                Value::i(result.seed as i64),
                Value::i(result.inputs as i64),
                Value::i(result.entities as i64),
                Value::s(format!("{:016x}", result.hash)),
            ]],
        );
        print!("{}", fmt.format("playtest", &table));
        return Ok(0);
    }
    let rows: Vec<Vec<Value>> = result
        .symptoms
        .iter()
        .take(8)
        .map(|s| {
            vec![
                Value::s(&s.kind),
                Value::i(s.frame as i64),
                Value::s(&s.detail),
            ]
        })
        .collect();
    let table = Value::table(
        vec!["symptom".into(), "frame".into(), "detail".into()],
        rows,
    );
    eprint!("{}", fmt.format("failed", &table));
    if let Some(repro) = &result.repro {
        println!("repro: {repro}");
    }
    Ok(1)
}

pub fn execute(
    root: &Path,
    seed: u64,
    frames: u64,
    timeout_ms: Option<u64>,
) -> Result<PlaytestResult, EngineError> {
    let config = EngineConfig::load(root)?;
    let mut project = Project::build(root, seed)?;
    let budget_ms = timeout_ms.unwrap_or(5000);
    let started = Instant::now();
    let keys = policy_keys(&config);
    let mut policy_rng = Rng::new(seed ^ 0x9e37_79b9_7f4a_7c15);
    let stall_limit = config.playtest.stall_frames.max(1);
    let leak_limit = config.playtest.leak_limit.max(1);
    let leak_growth = config.playtest.leak_growth.max(1);
    let mut events: Vec<InputEvent> = Vec::new();
    let mut symptoms: Vec<Symptom> = Vec::new();
    let mut held: Option<String> = None;
    let mut last_hash: Option<u64> = None;
    let mut stalled = 0u64;
    let mut baseline_entities: Option<usize> = None;
    let mut growth_frames = 0u64;
    let mut prev_entities = 0usize;
    let mut repro: Option<String> = None;
    let mut entities = 0usize;
    let mut frame = 0u64;
    while frame < frames {
        if started.elapsed().as_millis() as u64 > budget_ms {
            symptoms.push(Symptom {
                kind: "timeout".into(),
                frame,
                detail: format!("limite de {budget_ms} ms excedido"),
            });
            repro = save_repro(root, seed, &events, frame + 1, 0)?;
            break;
        }
        if frame.is_multiple_of(6) {
            if let Some(key) = held.take() {
                project.queue_input(&key, false);
                events.push(InputEvent {
                    frame,
                    key,
                    down: false,
                });
            }
            let pick = policy_rng.below(keys.len() as u64) as usize;
            let key = keys[pick].clone();
            if policy_rng.below(4) != 0 {
                project.queue_input(&key, true);
                events.push(InputEvent {
                    frame,
                    key: key.clone(),
                    down: true,
                });
                held = Some(key);
            }
        }
        let tick = project.clock.frame;
        if let Err(err) = project.run_frames(1) {
            let kind = if err.code == "E125" {
                "invariant"
            } else {
                "crash"
            };
            symptoms.push(Symptom {
                kind: kind.into(),
                frame: tick,
                detail: format!("{}: {}", err.code, err.msg),
            });
            let failed_frames = project.clock.frame + 1;
            let failed_events: Vec<InputEvent> = events
                .iter()
                .filter(|e| e.frame < failed_frames)
                .cloned()
                .collect();
            repro = save_repro_exact(root, seed, &failed_events, failed_frames, 0)?;
            frame += 1;
            break;
        }
        let world = project.world.lock().expect("poisoned");
        entities = world.active().len();
        let nan = world.active().into_iter().any(|e| {
            world
                .props(e)
                .map(|p| {
                    p.0.values()
                        .any(|v| matches!(v, PropValue::Float(f) if !f.is_finite()))
                })
                .unwrap_or(false)
        });
        drop(world);
        if nan {
            symptoms.push(Symptom {
                kind: "nan".into(),
                frame: project.clock.frame,
                detail: "prop numérica não finita no mundo".into(),
            });
            repro = save_repro(root, seed, &events, project.clock.frame, project.frame_hash)?;
            break;
        }
        if entities > leak_limit {
            symptoms.push(Symptom {
                kind: "entity_leak".into(),
                frame: project.clock.frame,
                detail: format!("{entities} entidades ativas > limite {leak_limit}"),
            });
            repro = save_repro(root, seed, &events, project.clock.frame, project.frame_hash)?;
            break;
        }
        if baseline_entities.is_none() {
            baseline_entities = Some(entities);
        }
        if entities > prev_entities {
            growth_frames += 1;
        } else {
            growth_frames = 0;
        }
        prev_entities = entities;
        if growth_frames >= 120 && entities > baseline_entities.unwrap_or(0) + leak_growth {
            symptoms.push(Symptom {
                kind: "entity_leak".into(),
                frame: project.clock.frame,
                detail: format!("crescimento contínuo até {entities} entidades"),
            });
            repro = save_repro(root, seed, &events, project.clock.frame, project.frame_hash)?;
            break;
        }
        if last_hash == Some(project.frame_hash) {
            stalled += 1;
        } else {
            stalled = 0;
            last_hash = Some(project.frame_hash);
        }
        if stalled >= stall_limit {
            symptoms.push(Symptom {
                kind: "softlock".into(),
                frame: project.clock.frame,
                detail: format!("sem progresso observável por {stall_limit} frames"),
            });
            repro = save_repro(root, seed, &events, project.clock.frame, project.frame_hash)?;
            break;
        }
        frame += 1;
    }
    Ok(PlaytestResult {
        frames: frame,
        seed,
        inputs: events.len(),
        entities,
        hash: project.frame_hash,
        symptoms,
        repro,
    })
}

fn policy_keys(config: &EngineConfig) -> Vec<String> {
    let mut keys: BTreeSet<String> = BTreeSet::new();
    for bound in config.input.values() {
        for key in bound {
            keys.insert(key.clone());
        }
    }
    if keys.is_empty() {
        for key in ["left", "right", "up", "down", "space", "z"] {
            keys.insert(key.to_string());
        }
    }
    keys.into_iter().collect()
}

fn save_repro(
    root: &Path,
    seed: u64,
    events: &[InputEvent],
    frames: u64,
    hash: u64,
) -> Result<Option<String>, EngineError> {
    let events: Vec<InputEvent> = events
        .iter()
        .filter(|e| e.frame < frames)
        .cloned()
        .collect();
    save_repro_exact(root, seed, &events, frames, hash)
}

fn save_repro_exact(
    root: &Path,
    seed: u64,
    events: &[InputEvent],
    frames: u64,
    hash: u64,
) -> Result<Option<String>, EngineError> {
    let frames = frames.max(1);
    let events: Vec<InputEvent> = events
        .iter()
        .filter(|e| e.frame < frames)
        .cloned()
        .collect();
    let text = crate::replay_format::encode(seed, frames, hash, &events)?;
    let path = root.join("out").join("playtest.toon");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            EngineError::new(
                "E108",
                format!("não consegui criar out/: {e}"),
                "verifique permissões do projeto",
            )
        })?;
    }
    std::fs::write(&path, text).map_err(|e| {
        EngineError::new(
            "E108",
            format!("não consegui gravar {}: {e}", path.display()),
            "verifique permissões de out/",
        )
    })?;
    Ok(Some("out/playtest.toon".to_string()))
}
