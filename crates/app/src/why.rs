//! `engine why <pergunta>` (§4.13/ENG-04-11): diagnóstico de domínio com
//! causas ranqueadas, evidência e `fix` — invisível, sem movimento,
//! comunicação/relações (`why_comm.rs`) e áudio (`why_audio.rs`). Read-only.

use std::path::Path;

use api::{EngineError, Formatter, Value};
use ecs::EntityId;

use crate::Project;
use crate::suggest;

#[derive(Debug, Clone)]
pub(crate) struct Cause {
    cause: String,
    evidence: String,
    fix: String,
}

impl Cause {
    pub(crate) fn new(
        cause: impl Into<String>,
        evidence: impl Into<String>,
        fix: impl Into<String>,
    ) -> Self {
        Self {
            cause: cause.into(),
            evidence: evidence.into(),
            fix: fix.into(),
        }
    }
}

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    query: &str,
    seed: u64,
    frames: u64,
    frames_set: bool,
) -> Result<i32, EngineError> {
    let mut project = Project::build(root, seed)?;
    project.run_frames(if frames_set { frames } else { 1 })?;
    let table = collect_value(&project, root, query)?;
    print!("{}", fmt.format("why", &table));
    Ok(0)
}

/// Valor estruturado de `why` (reutilizado pela tool MCP sem imprimir).
pub(crate) fn collect_value(
    project: &Project,
    root: &Path,
    query: &str,
) -> Result<Value, EngineError> {
    let causes = diagnose(project, root, query)?;
    let rows: Vec<Vec<Value>> = causes
        .iter()
        .map(|c| vec![Value::s(&c.cause), Value::s(&c.evidence), Value::s(&c.fix)])
        .collect();
    Ok(Value::table(
        vec!["cause".into(), "evidence".into(), "fix".into()],
        rows,
    ))
}

fn diagnose(project: &Project, root: &Path, query: &str) -> Result<Vec<Cause>, EngineError> {
    let lower = query.to_lowercase();
    let words: Vec<String> = lower.split_whitespace().map(|s| s.to_string()).collect();
    if words.iter().any(|w| {
        matches!(
            w.as_str(),
            "som"
                | "sound"
                | "audio"
                | "áudio"
                | "no-sound"
                | "mute"
                | "mudo"
                | "musica"
                | "música"
        )
    }) {
        return Ok(crate::why_audio::audio_causes(root));
    }
    if words.iter().any(|w| {
        matches!(
            w.as_str(),
            "message" | "mensagem" | "no-message" | "event" | "evento" | "no-event"
        )
    }) {
        return crate::why_comm::message_or_event(project, &words);
    }
    if words.iter().any(|w| {
        matches!(
            w.as_str(),
            "relation"
                | "relations"
                | "relação"
                | "relacoes"
                | "relações"
                | "attach"
                | "detach"
                | "attached"
                | "detached"
                | "socket"
                | "parent"
        )
    }) {
        return crate::why_comm::relation(project, &words);
    }
    let subject = words
        .iter()
        .find(|w| {
            !matches!(
                w.as_str(),
                "why"
                    | "invisible"
                    | "invisível"
                    | "invisivel"
                    | "not-moving"
                    | "nomove"
                    | "moving"
                    | "move"
                    | "movimento"
                    | "entidade"
                    | "no"
                    | "not"
            ) && !w.starts_with("why")
        })
        .or_else(|| words.last())
        .cloned()
        .unwrap_or_default();
    let is_invisible = words.iter().any(|w| {
        matches!(
            w.as_str(),
            "invisible" | "invisível" | "invisivel" | "aparece" | "sumiu"
        )
    });
    let is_moving = words.iter().any(|w| {
        matches!(
            w.as_str(),
            "not-moving" | "move" | "movimento" | "moving" | "parado" | "andando"
        )
    });
    if is_invisible && !is_moving {
        return crate::why_view::invisible(project, &subject);
    }
    movement(project, &subject)
}

pub(crate) fn entity_names(project: &Project) -> Vec<String> {
    let world = project.world.lock().expect("poisoned");
    let mut names = Vec::new();
    for entity in world.active() {
        if let Ok(Some(name)) = world.name(entity) {
            names.push(name.to_string());
        }
        if let Ok(tags) = world.tags(entity) {
            names.extend(tags.iter().cloned());
        }
    }
    names.sort();
    names.dedup();
    names
}

pub(crate) fn resolve_subject(project: &Project, token: &str) -> Result<EntityId, Vec<Cause>> {
    let world = project.world.lock().expect("poisoned");
    let normalized = token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
    if let Some(entity) = world.resolve(normalized) {
        return Ok(entity);
    }
    let tagged = world.by_tag(normalized);
    if tagged.len() == 1 {
        return Ok(tagged[0]);
    }
    drop(world);
    let names = entity_names(project);
    let hint = suggest::suggestion_owned(normalized, &names);
    Err(vec![Cause::new(
        format!("entidade não encontrada (ou removida): '{normalized}'"),
        format!("ativas no frame: {}", names.join(", ")),
        if hint.is_empty() {
            "confira a key/tag em engine state".into()
        } else {
            format!("{hint}; ou confira engine state")
        },
    )])
}

fn movement(project: &Project, token: &str) -> Result<Vec<Cause>, EngineError> {
    let entity = match resolve_subject(project, token) {
        Ok(e) => e,
        Err(causes) => return Ok(causes),
    };
    let mut causes = Vec::new();
    let world = project.world.lock().expect("poisoned");
    let name = world
        .name(entity)
        .ok()
        .flatten()
        .unwrap_or("<sem nome>")
        .to_string();
    match world.velocity(entity) {
        Err(_) => causes.push(Cause::new(
            "entidade sem componente Velocity",
            format!("{name}: physics só integra entidades com Velocity"),
            "adicione [entities.components.velocity] vx/vy ou use ent.set_vel (exige Transform)",
        )),
        Ok(v) => {
            if v.x.to_f64() == 0.0 && v.y.to_f64() == 0.0 {
                causes.push(Cause::new(
                    "velocidade zerada neste frame",
                    format!("{name}: vx=0, vy=0"),
                    "faça o controlador/input chamar ent.set_vel(e, vx, vy)",
                ));
            }
            if world.collider(entity).is_err() {
                causes.push(Cause::new(
                    "entidade sem Collider",
                    "system physics ignora deslocamento sem AABB",
                    "adicione [entities.components.collider] com w/h",
                ));
            }
            if world.collider(entity).ok().is_some_and(|c| c.solid) {
                causes.push(Cause::new(
                    "corpo sólido não é movido pelo physics",
                    "collider.solid = true",
                    "use solid = false para entidades que se movem",
                ));
            }
        }
    }
    let controller = world.controller(entity).cloned();
    match &controller {
        None => causes.push(Cause::new(
            "sem controlador nem sistema de IA",
            format!("{name}: [entities.controller] ausente"),
            "declare um controller ou mova por input/script",
        )),
        Some(cfg) => {
            let path = project
                .root_path()
                .join("controllers")
                .join(format!("{}.luau", cfg.module));
            match std::fs::read_to_string(&path) {
                Err(_) => causes.push(Cause::new(
                    format!("controller '{}' não encontrado", cfg.module),
                    format!("esperado {}", path.display()),
                    format!("crie controllers/{}.luau ou ajuste module", cfg.module),
                )),
                Ok(source) => {
                    if !source.contains("set_vel") && !source.contains("set_pos") {
                        causes.push(Cause::new(
                            format!("controller '{}' não altera velocidade/posição", cfg.module),
                            "fonte sem ent.set_vel/ent.set_pos",
                            "mova a entidade no update do controller",
                        ));
                    }
                    if source.contains("input.") {
                        let keys = project.input.lock().expect("poisoned").snapshot_state().0;
                        if keys.is_empty() {
                            causes.push(Cause::new(
                                "sem input pressionado no frame",
                                format!("{name}: controller lê input.* e nenhuma tecla está down"),
                                "passe input/replay/playtest; headless parado não se move",
                            ));
                        }
                    }
                }
            }
        }
    }
    let moved = world
        .velocity(entity)
        .ok()
        .is_some_and(|v| v.x.to_f64() != 0.0 || v.y.to_f64() != 0.0);
    if moved && causes.len() <= 1 {
        causes.push(Cause::new(
            "entidade tem velocidade; confira colisão/barreira",
            "Velocity não-zero; physics pode estar bloqueado por sólido",
            "use phys.sweep ou engine state --full para conferir colisores",
        ));
    }
    drop(world);
    causes.sort_rank();
    Ok(causes)
}

pub(crate) trait RankCauses {
    fn sort_rank(&mut self);
}

impl RankCauses for Vec<Cause> {
    fn sort_rank(&mut self) {
        self.dedup_by(|a, b| a.cause == b.cause && a.evidence == b.evidence);
    }
}
