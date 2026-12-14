//! Workspace panel (ENG-07-01-S02): varredura estável da árvore do projeto
//! para o painel lateral do editor. Não interpreta nem valida gameplay; apenas
//! lista arquivos e assets para navegação.

use std::path::{Path, PathBuf};

use api::EngineError;

use crate::document::validate_project;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub root: PathBuf,
    /// Arquivos relativos normalizados com `/`, em ordem estável.
    pub files: Vec<String>,
    /// Sprites reais em `assets/*.png` (nome sem extensão), em ordem estável.
    pub sprites: Vec<String>,
    pub scenes: Vec<String>,
    pub controllers: Vec<String>,
    pub systems: Vec<String>,
}

impl Workspace {
    /// Escaneia o projeto; falha com diagnóstico se não for um projeto válido.
    pub fn scan(root: &Path) -> Result<Self, EngineError> {
        validate_project(root)?;
        let mut files = Vec::new();
        collect(root, root, &mut files);
        files.sort();
        let mut workspace = Self {
            root: root.to_path_buf(),
            files,
            sprites: Vec::new(),
            scenes: Vec::new(),
            controllers: Vec::new(),
            systems: Vec::new(),
        };
        for path in &workspace.files {
            if let Some(name) = path
                .strip_prefix("assets/")
                .and_then(|p| p.strip_suffix(".png"))
                .filter(|p| !p.contains('/'))
            {
                workspace.sprites.push(name.to_string());
            } else if let Some(name) = path
                .strip_prefix("scenes/")
                .and_then(|p| p.strip_suffix(".toml"))
            {
                workspace.scenes.push(name.to_string());
            } else if let Some(name) = path
                .strip_prefix("controllers/")
                .and_then(|p| p.strip_suffix(".luau"))
            {
                workspace.controllers.push(name.to_string());
            } else if let Some(name) = path
                .strip_prefix("systems/")
                .and_then(|p| p.strip_suffix(".luau"))
            {
                workspace.systems.push(name.to_string());
            }
        }
        workspace.sprites.sort();
        workspace.scenes.sort();
        workspace.controllers.sort();
        workspace.systems.sort();
        Ok(workspace)
    }

    pub fn has_file(&self, rel: &str) -> bool {
        self.files.iter().any(|f| f == rel)
    }
}

fn collect(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if path.is_dir() {
            if matches!(
                name,
                "out" | "target" | ".git" | ".gitnexus" | "node_modules" | "types"
            ) {
                continue;
            }
            collect(root, &path, out);
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}
