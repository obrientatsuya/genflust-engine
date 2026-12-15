//! Shell do editor (ENG-07-01-S02): estado puro dos painéis Workspace, Asset
//! e Commands. A UI GPUI só lê este estado e despacha `ShellAction`; a CLI
//! continua sendo a fonte de verdade e o editor não executa simulação.

use std::path::Path;

use api::EngineError;

use crate::canvas::{CanvasAction, CanvasState};
use crate::document::{SpriteDocument, diagnose_references, open_sprite, validate_project};
use crate::keymap::CanvasKeymap;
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
        let document = open_sprite(root, sprite)?;
        let workspace = Workspace::scan(root)?;
        let diagnostics = diagnose_references(root)?;
        let canvas = CanvasState::with_viewport(document.width, document.height, 640, 480);
        let keymap = CanvasKeymap::default();
        Ok(Self {
            root: root.to_path_buf(),
            workspace,
            document,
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

    pub fn open_asset(&mut self, name: &str) -> Result<(), EngineError> {
        let document = open_sprite(&self.root, name)?;
        let workspace = Workspace::scan(&self.root)?;
        let diagnostics = diagnose_references(&self.root)?;
        self.canvas = CanvasState::with_viewport(document.width, document.height, 640, 480);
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
        let document = open_sprite(&self.root, &name)?;
        let workspace = Workspace::scan(&self.root)?;
        let diagnostics = diagnose_references(&self.root)?;
        self.canvas = CanvasState::with_viewport(document.width, document.height, 640, 480);
        self.document = document;
        self.workspace = workspace;
        self.diagnostics = diagnostics;
        self.status = "workspace atualizado".into();
        self.last_error = None;
        Ok(())
    }
}
