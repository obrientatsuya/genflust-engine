//! Implementações built-in e data-driven de `api::Panel`/`api::Fx`
//! (ENG-08-04/05): mesma linguagem visual (cor + ícone) em todos os painéis.
use api::{Fx, FxSignal, ObservationEvent, Panel, PanelContext, PanelLine};

use crate::spec::{Spec, icon_for_role, spec};
use crate::theme::Role;

pub struct ActivityPanel {
    id: String,
    title: String,
    lines: Vec<PanelLine>,
    capacity: usize,
}

impl ActivityPanel {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            lines: Vec::new(),
            capacity: 8,
        }
    }
}

impl Panel for ActivityPanel {
    fn id(&self) -> &str {
        &self.id
    }
    fn title(&self) -> &str {
        &self.title
    }
    fn on_event(&mut self, event: &ObservationEvent) {
        let spec = spec(&event.kind);
        if self.lines.len() >= self.capacity {
            self.lines.remove(0);
        }
        self.lines.push(PanelLine {
            role: spec.role.as_str(),
            icon: spec.icon,
            title: event.kind.clone(),
            detail: crate::spec::label_for(event),
            tick: event.tick,
        });
    }
    fn render(&self, _context: &PanelContext) -> Vec<PanelLine> {
        self.lines.clone()
    }
    fn clear(&mut self) {
        self.lines.clear();
    }
}

pub struct TaskPanel {
    id: String,
    title: String,
    completed: u64,
    last: Option<PanelLine>,
}

impl TaskPanel {
    pub fn new() -> Self {
        Self {
            id: "task".into(),
            title: "Tarefa".into(),
            completed: 0,
            last: None,
        }
    }
}

impl Default for TaskPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl Panel for TaskPanel {
    fn id(&self) -> &str {
        &self.id
    }
    fn title(&self) -> &str {
        &self.title
    }
    fn on_event(&mut self, event: &ObservationEvent) {
        if event.kind == "task_done" {
            let rejected = event.field("ok").as_deref() == Some("false");
            if !rejected {
                self.completed += 1;
            }
            self.last = Some(PanelLine {
                role: if rejected { "error" } else { "ok" },
                icon: if rejected { "alert" } else { "flag" },
                title: if rejected {
                    "tarefa não concluída".into()
                } else {
                    "tarefa concluída".into()
                },
                detail: event.field("task").unwrap_or_default(),
                tick: event.tick,
            });
        }
    }
    fn render(&self, context: &PanelContext) -> Vec<PanelLine> {
        let mut lines = vec![PanelLine {
            role: "new",
            icon: "task",
            title: if context.task.is_empty() {
                "sem tarefa definida".into()
            } else {
                context.task.clone()
            },
            detail: format!("{} concluída(s) · rev {}", self.completed, context.revision),
            tick: context.tick,
        }];
        if let Some(last) = &self.last {
            lines.push(last.clone());
        }
        lines
    }
}

pub struct SemanticFx {
    id: String,
    active: Option<FxSignal>,
    remaining: u32,
    spec: Option<Spec>,
}

impl SemanticFx {
    pub fn new() -> Self {
        Self {
            id: "semantic".into(),
            active: None,
            remaining: 0,
            spec: None,
        }
    }
}

impl Default for SemanticFx {
    fn default() -> Self {
        Self::new()
    }
}

impl Fx for SemanticFx {
    fn id(&self) -> &str {
        &self.id
    }
    fn on_event(&mut self, event: &ObservationEvent) -> Option<FxSignal> {
        let spec = spec(&event.kind);
        self.spec = Some(spec);
        let signal = FxSignal {
            role: spec.role.as_str(),
            icon: spec.icon,
            color: 0,
            duration_ms: spec.duration_ms,
            shake: spec.motion && spec.role == Role::Error,
            motion: spec.motion,
        };
        self.active = Some(signal.clone());
        self.remaining = signal.duration_ms;
        Some(signal)
    }
    fn tick(&mut self, dt_ms: u32) {
        self.remaining = self.remaining.saturating_sub(dt_ms);
        if self.remaining == 0 {
            self.active = None;
        }
    }
    fn active(&self) -> Option<FxSignal> {
        self.active.clone()
    }
    fn reset(&mut self) {
        self.active = None;
        self.remaining = 0;
    }
}

pub struct DataPanel {
    id: String,
    title: String,
    role: Role,
    filter: Option<String>,
    lines: Vec<PanelLine>,
    capacity: usize,
}

impl DataPanel {
    pub fn new(id: &str, title: &str, role: Role, filter: Option<String>) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            role,
            filter,
            lines: Vec::new(),
            capacity: 12,
        }
    }
}

impl Panel for DataPanel {
    fn id(&self) -> &str {
        &self.id
    }
    fn title(&self) -> &str {
        &self.title
    }
    fn on_event(&mut self, event: &ObservationEvent) {
        if self.filter.as_deref().is_some_and(|f| f != event.kind) {
            return;
        }
        if self.lines.len() >= self.capacity {
            self.lines.remove(0);
        }
        let spec = spec(&event.kind);
        self.lines.push(PanelLine {
            role: if self.role == spec.role {
                self.role.as_str()
            } else {
                spec.role.as_str()
            },
            icon: if self.role == spec.role {
                icon_for_role(self.role)
            } else {
                spec.icon
            },
            title: event.kind.clone(),
            detail: crate::spec::label_for(event),
            tick: event.tick,
        });
    }
    fn render(&self, _context: &PanelContext) -> Vec<PanelLine> {
        self.lines.clone()
    }
    fn clear(&mut self) {
        self.lines.clear();
    }
}

pub struct DataFx {
    id: String,
    role: Role,
    event: String,
    active: Option<FxSignal>,
    remaining: u32,
}

impl DataFx {
    pub fn new(id: &str, role: Role, event: &str) -> Self {
        Self {
            id: id.to_string(),
            role,
            event: event.to_string(),
            active: None,
            remaining: 0,
        }
    }
}

impl Fx for DataFx {
    fn id(&self) -> &str {
        &self.id
    }
    fn on_event(&mut self, event: &ObservationEvent) -> Option<FxSignal> {
        if event.kind != self.event {
            return None;
        }
        let signal = FxSignal {
            role: self.role.as_str(),
            icon: icon_for_role(self.role),
            color: 0,
            duration_ms: 260,
            shake: self.role == Role::Error,
            motion: self.role != Role::Change,
        };
        self.active = Some(signal.clone());
        self.remaining = 260;
        Some(signal)
    }
    fn tick(&mut self, dt_ms: u32) {
        self.remaining = self.remaining.saturating_sub(dt_ms);
        if self.remaining == 0 {
            self.active = None;
        }
    }
    fn active(&self) -> Option<FxSignal> {
        self.active.clone()
    }
    fn reset(&mut self) {
        self.active = None;
        self.remaining = 0;
    }
}
