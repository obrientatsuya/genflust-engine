//! Shell do editor (ENG-07-01-S02): estado puro dos painéis Workspace, Asset
//! e Commands. A UI GPUI só lê este estado e despacha `ShellAction`; a CLI
//! continua sendo a fonte de verdade e o editor não executa simulação.

use std::path::Path;

use api::EngineError;

use crate::document::{SpriteDocument, diagnose_references, open_sprite, validate_project};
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
        Ok(Self {
            root: root.to_path_buf(),
            workspace,
            document,
            panel: Panel::Asset,
            diagnostics,
            status: format!("asset aberto: {sprite}"),
            last_error: None,
        })
    }

    pub fn title(&self) -> String {
        format!(
            "Genflust Editor — {} ({}x{})",
            self.document.name, self.document.width, self.document.height
        )
    }

    pub fn open_asset(&mut self, name: &str) -> Result<(), EngineError> {
        let document = open_sprite(&self.root, name)?;
        let workspace = Workspace::scan(&self.root)?;
        let diagnostics = diagnose_references(&self.root)?;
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

    pub fn refresh(&mut self) -> Result<(), EngineError> {
        let name = self.document.name.clone();
        let document = open_sprite(&self.root, &name)?;
        let workspace = Workspace::scan(&self.root)?;
        let diagnostics = diagnose_references(&self.root)?;
        self.document = document;
        self.workspace = workspace;
        self.diagnostics = diagnostics;
        self.status = "workspace atualizado".into();
        self.last_error = None;
        Ok(())
    }
}
