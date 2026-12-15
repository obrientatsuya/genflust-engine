//! Registro de painéis, temas e reações de evento do Live View
//! (ENG-08-04-S01/S02): plugins built-in e de projeto atrás dos contratos
//! `api::Panel`/`api::Fx`; falha opcional remove a ferramenta e diagnostica.
use std::collections::BTreeMap;
use std::path::Path;

use api::{Fx, FxSignal, ObservationEvent, Panel, PanelContext, PanelLine};

use crate::builtin_plugins::{ActivityPanel, DataFx, DataPanel, TaskPanel};
use crate::theme::{Role, Theme};

pub struct LiveRegistry {
    panels: Vec<Box<dyn Panel>>,
    fx: Vec<Box<dyn Fx>>,
    themes: BTreeMap<String, Theme>,
    pub diagnostics: Vec<String>,
}

impl Default for LiveRegistry {
    fn default() -> Self {
        Self::builtin()
    }
}

impl LiveRegistry {
    pub fn empty() -> Self {
        Self {
            panels: Vec::new(),
            fx: Vec::new(),
            themes: BTreeMap::new(),
            diagnostics: Vec::new(),
        }
    }

    pub fn builtin() -> Self {
        let mut reg = Self::empty();
        reg.register_panel(Box::new(ActivityPanel::new("activity", "Atividade")));
        reg.register_panel(Box::new(TaskPanel::new()));
        for (name, theme) in [
            ("default", Theme::default()),
            (
                "neon",
                Theme {
                    name: "neon".into(),
                    frame: 13,
                    accent: 13,
                    ..Theme::default()
                },
            ),
            (
                "high_contrast",
                Theme {
                    name: "high_contrast".into(),
                    bg: 0,
                    surface: 0,
                    frame: 15,
                    text: 7,
                    muted: 7,
                    accent: 10,
                    intensity: 1,
                    ..Theme::default()
                },
            ),
        ] {
            reg.register_theme(name, theme);
        }
        reg
    }

    pub fn register_panel(&mut self, panel: Box<dyn Panel>) {
        self.panels.retain(|p| p.id() != panel.id());
        self.panels.push(panel);
    }

    pub fn register_fx(&mut self, fx: Box<dyn Fx>) {
        self.fx.retain(|f| f.id() != fx.id());
        self.fx.push(fx);
    }

    pub fn register_theme(&mut self, name: &str, theme: Theme) {
        self.themes.insert(name.to_string(), theme);
    }

    pub fn panel_ids(&self) -> Vec<&str> {
        self.panels.iter().map(|p| p.id()).collect()
    }

    pub fn fx_ids(&self) -> Vec<&str> {
        self.fx.iter().map(|f| f.id()).collect()
    }

    pub fn theme_names(&self) -> Vec<&str> {
        self.themes.keys().map(String::as_str).collect()
    }

    pub fn theme(&self, name: &str) -> Option<&Theme> {
        self.themes.get(name)
    }

    pub fn on_event(&mut self, event: &ObservationEvent) {
        for panel in &mut self.panels {
            panel.on_event(event);
        }
    }

    pub fn fx_signals(&mut self, event: &ObservationEvent) -> Vec<FxSignal> {
        self.fx
            .iter_mut()
            .filter_map(|fx| fx.on_event(event))
            .collect()
    }

    pub fn tick(&mut self, dt_ms: u32) {
        for fx in &mut self.fx {
            fx.tick(dt_ms);
        }
    }

    pub fn render_panels(&self, context: &PanelContext) -> Vec<(String, Vec<PanelLine>)> {
        self.panels
            .iter()
            .map(|panel| (panel.id().to_string(), panel.render(context)))
            .collect()
    }

    pub fn active_fx(&self) -> Vec<FxSignal> {
        self.fx.iter().filter_map(|fx| fx.active()).collect()
    }

    /// Lê `plugins/*/plugin.toml` procurando `[[live]]`; plugin opcional com
    /// entrada inválida é removido com diagnóstico; obrigatório falha E162.
    pub fn load_project_plugins(&mut self, root: &Path) -> Result<(), api::EngineError> {
        let dir = root.join("plugins");
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Ok(());
        };
        let mut plugin_dirs: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        plugin_dirs.sort();
        for plugin_dir in plugin_dirs {
            let manifest = plugin_dir.join("plugin.toml");
            if !manifest.is_file() {
                continue;
            }
            let name = plugin_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("plugin")
                .to_string();
            let text = std::fs::read_to_string(&manifest).map_err(|e| {
                api::EngineError::new(
                    "E162",
                    format!("não consegui ler {}: {e}", manifest.display()),
                    "verifique permissões do plugin",
                )
            })?;
            let table: toml::Table = toml::from_str(&text).map_err(|e| {
                api::EngineError::new(
                    "E162",
                    format!("plugin.toml inválido ({name}): {e}"),
                    "corrija o TOML do plugin ou marque optional = true",
                )
            })?;
            let optional = table
                .get("optional")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let live_entries = table.get("live").and_then(|v| v.as_array());
            let Some(live_entries) = live_entries else {
                continue;
            };
            let before = self.snapshot_markers();
            let mut failure: Option<String> = None;
            let mut pending_panels: Vec<Box<dyn Panel>> = Vec::new();
            let mut pending_fx: Vec<Box<dyn Fx>> = Vec::new();
            let mut pending_themes: Vec<(String, Theme)> = Vec::new();
            for entry in live_entries {
                match parse_live_entry(entry, &plugin_dir) {
                    Ok(LiveEntry::Panel(panel)) => pending_panels.push(panel),
                    Ok(LiveEntry::Fx(fx)) => pending_fx.push(fx),
                    Ok(LiveEntry::Theme(id, theme)) => pending_themes.push((id, theme)),
                    Err(msg) => {
                        failure = Some(msg);
                        break;
                    }
                }
            }
            if let Some(msg) = failure {
                if optional {
                    self.diagnostics.push(format!(
                        "plugin opcional '{name}' removido do Live View: {msg}"
                    ));
                    let _ = before;
                    continue;
                }
                return Err(api::EngineError::new(
                    "E162",
                    format!("plugin '{name}' tem Live View inválido: {msg}"),
                    "corrija [[live]] em plugin.toml ou marque optional = true",
                ));
            }
            for panel in pending_panels {
                self.register_panel(panel);
            }
            for fx in pending_fx {
                self.register_fx(fx);
            }
            for (id, theme) in pending_themes {
                self.register_theme(&id, theme);
            }
        }
        Ok(())
    }

    fn snapshot_markers(&self) -> (usize, usize, usize) {
        (self.panels.len(), self.fx.len(), self.themes.len())
    }
}

enum LiveEntry {
    Panel(Box<dyn Panel>),
    Fx(Box<dyn Fx>),
    Theme(String, Theme),
}

fn parse_live_entry(entry: &toml::Value, plugin_dir: &Path) -> Result<LiveEntry, String> {
    let table = entry
        .as_table()
        .ok_or("entrada [[live]] precisa ser tabela")?;
    let kind = table
        .get("kind")
        .and_then(|v| v.as_str())
        .ok_or("campo kind ausente (panel|fx|theme)")?;
    let id = table
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or("campo id ausente")?;
    if !api_valid_id(id) {
        return Err(format!("id inválido: {id:?}"));
    }
    let role = table.get("role").and_then(|v| v.as_str()).unwrap_or("ok");
    let role = parse_role(role)?;
    let filter = table
        .get("event")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    match kind {
        "panel" => {
            let title = table
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or(id)
                .to_string();
            Ok(LiveEntry::Panel(Box::new(DataPanel::new(
                id, &title, role, filter,
            ))))
        }
        "fx" => {
            let event = filter.ok_or("fx exige campo event")?;
            Ok(LiveEntry::Fx(Box::new(DataFx::new(id, role, &event))))
        }
        "theme" => {
            let rel = table
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or("theme exige campo path")?;
            let (theme, warnings) = Theme::load_report(plugin_dir, rel)
                .map_err(|e| format!("tema do plugin inválido: {}", e.msg))?;
            if !warnings.is_empty() {
                return Err(format!(
                    "tema com campos inválidos: {}",
                    warnings.join("; ")
                ));
            }
            Ok(LiveEntry::Theme(id.to_string(), theme))
        }
        other => Err(format!("kind desconhecido: {other}")),
    }
}

fn api_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

fn parse_role(role: &str) -> Result<Role, String> {
    match role {
        "ok" => Ok(Role::Ok),
        "error" => Ok(Role::Error),
        "change" => Ok(Role::Change),
        "new" => Ok(Role::New),
        other => Err(format!("role inválido: {other}")),
    }
}

// ---- Built-ins e plugins de dados (implementações de api::Panel/api::Fx) ----
