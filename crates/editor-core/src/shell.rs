//! Shell do editor (ENG-07-01-S02): estado puro dos painéis Workspace, Asset
//! e Commands. A UI GPUI lê este estado e despacha ações; a CLI continua
//! sendo a fonte de verdade e o editor não executa simulação.
use std::path::Path;

use api::EngineError;

use crate::SpriteDocument;
use crate::canvas::{CanvasAction, CanvasState};
use crate::document::{diagnose_references, validate_project};
use crate::keymap::CanvasKeymap;
use crate::session::{EditSession, Tool};
use crate::workspace::Workspace;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Workspace,
    Asset,
    Commands,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellAction {
    Refresh,
    ReloadAsset,
    Check,
}

impl ShellAction {
    pub fn label(&self) -> &'static str {
        match self {
            ShellAction::Refresh => "Atualizar workspace",
            ShellAction::ReloadAsset => "Recarregar asset",
            ShellAction::Check => "Validar projeto",
        }
    }

    pub fn all() -> [ShellAction; 3] {
        [
            ShellAction::Refresh,
            ShellAction::ReloadAsset,
            ShellAction::Check,
        ]
    }
}

#[derive(Debug, Clone)]
pub struct ShellState {
    pub root: std::path::PathBuf,
    pub workspace: Workspace,
    pub document: SpriteDocument,
    pub session: EditSession,
    pub canvas: CanvasState,
    pub keymap: CanvasKeymap,
    pub panel: Panel,
    pub diagnostics: Vec<String>,
    pub status: String,
    pub last_error: Option<String>,
}

impl ShellState {
    /// Abre o shell já no asset pedido (com diagnóstico de referência inválida).
    pub fn open(root: &Path, sprite: &str) -> Result<Self, EngineError> {
        let session = EditSession::open(root, sprite)?;
        let document = session.doc.clone();
        let workspace = Workspace::scan(root)?;
        let diagnostics = diagnose_references(root)?;
        let canvas = CanvasState::with_viewport(document.width, document.height, 640, 480);
        let keymap = CanvasKeymap::default();
        Ok(Self {
            root: root.to_path_buf(),
            workspace,
            document,
            session,
            canvas,
            keymap,
            panel: Panel::Asset,
            diagnostics,
            status: format!("asset aberto: {sprite}"),
            last_error: None,
        })
    }

    pub fn title(&self) -> String {
        format!(
            "Genflust Editor — {} ({}x{}) @ {}x",
            self.document.name, self.document.width, self.document.height, self.canvas.zoom
        )
    }

    pub fn sync_from_session(&mut self) {
        self.document = self.session.doc.clone();
        self.canvas.sprite_w = self.document.width.max(1);
        self.canvas.sprite_h = self.document.height.max(1);
    }

    pub fn open_asset(&mut self, name: &str) -> Result<(), EngineError> {
        let session = EditSession::open(&self.root, name)?;
        let document = session.doc.clone();
        let workspace = Workspace::scan(&self.root)?;
        let diagnostics = diagnose_references(&self.root)?;
        self.canvas = CanvasState::with_viewport(document.width, document.height, 640, 480);
        self.session = session;
        self.document = document;
        self.workspace = workspace;
        self.diagnostics = diagnostics;
        self.status = format!("asset aberto: {name}");
        self.last_error = None;
        Ok(())
    }

    /// Aplica uma ação de comando de forma determinística e observável.
    pub fn apply(&mut self, action: ShellAction) -> Result<(), EngineError> {
        match action {
            ShellAction::Refresh => self.refresh(),
            ShellAction::ReloadAsset => {
                let name = self.document.name.clone();
                self.open_asset(&name)
            }
            ShellAction::Check => {
                validate_project(&self.root)?;
                self.diagnostics = diagnose_references(&self.root)?;
                self.status = if self.diagnostics.is_empty() {
                    "check: ok".into()
                } else {
                    format!("check: {} diagnóstico(s)", self.diagnostics.len())
                };
                self.last_error = None;
                Ok(())
            }
        }
    }

    /// Ações de canvas (ENG-07-02); não alteram pixels do documento.
    pub fn apply_canvas(&mut self, action: CanvasAction) {
        self.canvas.apply(action);
        self.status = self.canvas.status_label();
        self.last_error = None;
    }

    pub fn set_canvas_cursor(&mut self, x: f64, y: f64) {
        self.canvas.set_cursor(x, y);
        self.status = self.canvas.status_label();
    }

    /// Zoom ancorado no cursor (roda do mouse): mantém o pixel sob o ponto.
    pub fn zoom_canvas_at(&mut self, zoom: u32, x: f64, y: f64) {
        self.canvas.zoom_at(zoom, x, y);
        self.status = self.canvas.status_label();
        self.last_error = None;
    }

    pub fn pan_canvas(&mut self, dx: f64, dy: f64) {
        self.canvas.pan(dx, dy);
        self.status = self.canvas.status_label();
        self.last_error = None;
    }

    pub fn set_canvas_viewport(&mut self, width: u32, height: u32) {
        self.canvas.set_viewport(width, height);
    }

    pub fn rebind_canvas(&mut self, action: CanvasAction, key: &str) -> Result<(), EngineError> {
        self.keymap.rebind(action, key)?;
        self.status = format!("atalho {}: {}", action.label(), self.keymap.key(action));
        self.last_error = None;
        Ok(())
    }

    pub fn refresh(&mut self) -> Result<(), EngineError> {
        let name = self.document.name.clone();
        self.open_asset(&name)?;
        self.status = "workspace atualizado".into();
        Ok(())
    }

    // ---- Ações de edição (ENG-07-03..11) usadas pela UI e pelos testes ----

    pub fn set_tool(&mut self, tool: Tool) {
        self.session.set_tool(tool);
        self.sync_from_session();
        self.status = format!("ferramenta: {}", tool.label());
        self.last_error = None;
    }

    pub fn set_color(&mut self, index: u8) {
        match self.session.set_color(index) {
            Ok(()) => {
                self.status = format!("cor {index}");
                self.last_error = None;
            }
            Err(e) => self.last_error = Some(format!("{}: {}", e.code, e.msg)),
        }
    }

    pub fn pointer_down(&mut self, x: i32, y: i32) -> Result<(), EngineError> {
        self.session.pointer_down(x, y)?;
        self.sync_from_session();
        self.status = format!("{} @ {x},{y}", self.session.tool.label());
        self.last_error = None;
        Ok(())
    }

    pub fn pointer_move(&mut self, x: i32, y: i32) {
        let _ = self.session.pointer_move(x, y);
        self.sync_from_session();
    }

    pub fn pointer_up(&mut self) -> Result<(), EngineError> {
        match self.session.pointer_up() {
            Ok(()) => {
                self.sync_from_session();
                self.status = "ok".into();
                self.last_error = None;
                Ok(())
            }
            Err(e) => {
                self.sync_from_session();
                self.last_error = Some(format!("{}: {}", e.code, e.msg));
                Err(e)
            }
        }
    }

    pub fn cancel_gesture(&mut self) {
        if self.session.cancel_gesture() {
            self.sync_from_session();
            self.status = "gesto cancelado".into();
        }
        self.last_error = None;
    }

    pub fn undo(&mut self) {
        if let Some(label) = self.session.undo() {
            self.sync_from_session();
            self.status = format!("desfeito: {label}");
        }
    }

    pub fn redo(&mut self) {
        if let Some(label) = self.session.redo() {
            self.sync_from_session();
            self.status = format!("refeito: {label}");
        }
    }

    pub fn save(&mut self) -> Result<(), EngineError> {
        match self.session.save() {
            Ok(()) => {
                self.sync_from_session();
                self.status = format!("salvo: {}", self.document.name);
                self.last_error = None;
                Ok(())
            }
            Err(e) => {
                self.sync_from_session();
                self.last_error = Some(format!("{}: {}", e.code, e.msg));
                Err(e)
            }
        }
    }
}
