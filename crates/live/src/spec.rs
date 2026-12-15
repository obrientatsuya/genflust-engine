//! Linguagem visual única do Live View (ENGINE_VISION2 §7.2 / ENG-08-05):
//! mesma cor, ícone e categoria para o mesmo evento em feed, painel, timeline
//! e efeito. Cores semânticas fixas: ok=verde, error=vermelho, change=amarelo,
//! new=azul.
use api::{ObservationEvent, Value};

use crate::theme::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    File,
    Reload,
    Check,
    Test,
    Task,
    Entity,
    State,
    Asset,
    Scene,
    Runtime,
    Playtest,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::File => "file",
            Category::Reload => "reload",
            Category::Check => "check",
            Category::Test => "test",
            Category::Task => "task",
            Category::Entity => "entity",
            Category::State => "state",
            Category::Asset => "asset",
            Category::Scene => "scene",
            Category::Runtime => "runtime",
            Category::Playtest => "playtest",
        }
    }

    pub fn all() -> [Category; 11] {
        [
            Category::File,
            Category::Reload,
            Category::Check,
            Category::Test,
            Category::Task,
            Category::Entity,
            Category::State,
            Category::Asset,
            Category::Scene,
            Category::Runtime,
            Category::Playtest,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    pub role: Role,
    pub icon: &'static str,
    pub duration_ms: u32,
    pub motion: bool,
    pub category: Category,
}

pub fn icon_for_role(role: Role) -> &'static str {
    match role {
        Role::Ok => "check",
        Role::Error => "alert",
        Role::Change => "pencil",
        Role::New => "plus",
    }
}

pub fn is_known(kind: &str) -> bool {
    matches!(
        kind,
        "file_changed"
            | "reload"
            | "check_ok"
            | "cycle_ok"
            | "check_fail"
            | "cycle_fail"
            | "test_pass"
            | "test_fail"
            | "error"
            | "missing_asset"
            | "sprite_missing"
            | "entity_spawned"
            | "entity_removed"
            | "state_changed"
            | "task_done"
            | "scene_changed"
            | "run_started"
            | "run_finished"
            | "message"
            | "event"
            | "playtest"
    )
}

pub fn spec(kind: &str) -> Spec {
    let s =
        |role: Role, icon: &'static str, duration_ms: u32, motion: bool, category: Category| Spec {
            role,
            icon,
            duration_ms,
            motion,
            category,
        };
    match kind {
        "file_changed" => s(Role::Change, "pencil", 300, true, Category::File),
        "reload" => s(Role::New, "refresh", 380, true, Category::Reload),
        "check_ok" | "cycle_ok" => s(Role::Ok, "check", 400, true, Category::Check),
        "check_fail" | "cycle_fail" => s(Role::Error, "alert", 400, true, Category::Check),
        "test_pass" => s(Role::Ok, "check", 400, true, Category::Test),
        "test_fail" => s(Role::Error, "alert", 400, true, Category::Test),
        "error" => s(Role::Error, "alert", 400, true, Category::Runtime),
        "missing_asset" | "sprite_missing" => s(Role::Change, "image", 350, true, Category::Asset),
        "entity_spawned" => s(Role::New, "plus", 300, true, Category::Entity),
        "entity_removed" => s(Role::Change, "minus", 260, false, Category::Entity),
        "state_changed" => s(Role::Change, "pulse", 220, false, Category::State),
        "task_done" => s(Role::Ok, "flag", 400, true, Category::Task),
        "scene_changed" => s(Role::New, "layers", 320, true, Category::Scene),
        "run_started" | "run_finished" => s(Role::New, "play", 220, false, Category::Runtime),
        "message" => s(Role::Change, "message", 220, false, Category::Runtime),
        "event" => s(Role::Change, "bell", 220, false, Category::Runtime),
        "playtest" => s(Role::New, "bot", 320, true, Category::Playtest),
        _ => s(Role::Change, "dot", 200, false, Category::Runtime),
    }
}

pub fn label_for(event: &ObservationEvent) -> String {
    let detail = payload_field(event);
    match detail {
        Some(detail) if !detail.is_empty() => format!("{}: {detail}", event.kind),
        _ => event.kind.clone(),
    }
}

pub fn payload_field(event: &ObservationEvent) -> Option<String> {
    for key in [
        "msg", "name", "file", "path", "mode", "error", "detail", "reason", "expected", "actual",
        "code", "task", "asset", "label", "value",
    ] {
        if let Some(value) = event.field(key) {
            return Some(value);
        }
    }
    match &event.payload {
        Value::Str(s) if !s.is_empty() => Some(s.clone()),
        Value::Int(i) => Some(i.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

pub fn entity_of(event: &ObservationEvent) -> Option<String> {
    event.field("entity").or_else(|| event.field("id"))
}

pub fn evidence_of(event: &ObservationEvent) -> String {
    let mut parts = Vec::new();
    for key in [
        "code", "file", "line", "msg", "expected", "actual", "reason", "detail", "name", "asset",
    ] {
        if let Some(value) = event.field(key) {
            parts.push(format!("{key}={value}"));
        }
    }
    if parts.is_empty() {
        event.kind.clone()
    } else {
        parts.join(" ")
    }
}
