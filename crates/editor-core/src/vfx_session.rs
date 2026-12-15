//! Sessão do editor de VFX (ENG-08-01..03): documento TOML + preview que roda
//! o mesmo `Juice` do runtime + histórico + conflito externo (E154).
use std::path::PathBuf;

use api::EngineError;
use cli::EngineConfig;
use juice::{
    PreviewFrame, VfxDependencies, VfxDoc, VfxPreviewSim, dependency_errors, load_vfx_file,
    render_vfx, vfx_revision,
};

use crate::document::{project_palette, validate_project};
use crate::persist::ConflictPolicy;
use crate::save::write_atomic;
use crate::vfx_history::VfxHistory;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VfxIssue {
    pub code: &'static str,
    pub msg: String,
    pub fix: String,
}

pub struct VfxSession {
    pub root: PathBuf,
    pub name: String,
    pub path: PathBuf,
    pub doc: VfxDoc,
    pub revision: String,
    pub history: VfxHistory,
    pub preview: VfxPreviewSim,
    pub issues: Vec<VfxIssue>,
    pub status: String,
    pub palette: gfx::Palette,
}

impl VfxSession {
    /// Abre `vfx/<nome>.toml`; ausente cria template em memória (salvar cria).
    pub fn open(root: &std::path::Path, name: &str) -> Result<Self, EngineError> {
        validate_project(root)?;
        if !juice::valid_name(name) {
            return Err(EngineError::new(
                "E151",
                format!("nome de VFX inválido: {name:?}"),
                "use lower_snake_case (a-z, 0-9, _ ou -)",
            ));
        }
        let path = root.join("vfx").join(format!("{name}.toml"));
        let (doc, revision, status) = if path.is_file() {
            let doc = load_vfx_file(&path)?;
            let rev = vfx_revision(&path)?;
            let status = format!("efeito aberto: {name}");
            (doc, rev, status)
        } else {
            (
                VfxDoc::template(name),
                String::new(),
                format!("novo efeito '{name}' — salvar cria vfx/{name}.toml"),
            )
        };
        let preview = VfxPreviewSim::new(doc.clone(), (160.0, 90.0));
        let palette = project_palette(root).unwrap_or_default();
        let mut session = Self {
            root: root.to_path_buf(),
            name: name.to_string(),
            path,
            doc,
            revision,
            history: VfxHistory::new(),
            preview,
            issues: Vec::new(),
            status,
            palette,
        };
        session.refresh_issues();
        Ok(session)
    }

    /// Abre apenas se `vfx/<nome>.toml` já existe (diagnóstico antes da
    /// janela, como no editor de sprites).
    pub fn open_existing(root: &std::path::Path, name: &str) -> Result<Self, EngineError> {
        validate_project(root)?;
        if !juice::valid_name(name) {
            return Err(EngineError::new(
                "E151",
                format!("nome de VFX inválido: {name:?}"),
                "use lower_snake_case (a-z, 0-9, _ ou -)",
            ));
        }
        let path = root.join("vfx").join(format!("{name}.toml"));
        if !path.is_file() {
            return Err(EngineError::new(
                "E151",
                format!("efeito de VFX não encontrado: {name}"),
                format!("crie vfx/{name}.toml (ex.: copie examples/vfx/explosion.toml)"),
            )
            .at(format!("vfx/{name}.toml"), 0));
        }
        Self::open(root, name)
    }

    /// Executa uma edição como um comando de histórico; valida ANTES de
    /// trocar o preview (destino/faixa inválidos = E160 sem efeito colateral).
    pub fn edit<R>(
        &mut self,
        label: &str,
        f: impl FnOnce(&mut VfxDoc) -> Result<R, EngineError>,
    ) -> Result<R, EngineError> {
        let before = self.doc.clone();
        let result = match f(&mut self.doc) {
            Ok(r) => r,
            Err(e) => {
                self.doc = before;
                return Err(e);
            }
        };
        if let Err(err) = self.doc.validate() {
            self.doc = before;
            return Err(err);
        }
        if before != self.doc
            && let Err(err) = self.history.record(label, &before, &self.doc)
        {
            self.doc = before;
            return Err(err);
        }
        self.preview.reload(self.doc.clone());
        self.status = label.to_string();
        self.refresh_issues();
        Ok(result)
    }

    pub fn undo(&mut self) -> Option<String> {
        let (label, doc) = self.history.undo()?;
        self.doc = doc;
        self.preview.reload(self.doc.clone());
        self.status = format!("desfeito: {label}");
        self.refresh_issues();
        Some(label)
    }

    pub fn redo(&mut self) -> Option<String> {
        let (label, doc) = self.history.redo()?;
        self.doc = doc;
        self.preview.reload(self.doc.clone());
        self.status = format!("refeito: {label}");
        self.refresh_issues();
        Some(label)
    }

    pub fn project_features(&self) -> Vec<String> {
        EngineConfig::load(&self.root)
            .map(|c| c.features)
            .unwrap_or_default()
    }

    pub fn dependency_errors(&self) -> Vec<EngineError> {
        let features = self.project_features();
        let assets = self.root.join("assets");
        dependency_errors(&self.doc, &features, |name| {
            assets.join(format!("{name}.png")).is_file()
        })
    }

    /// Dependências externas do efeito (inspetor) + erros do projeto atual.
    pub fn dependencies(&self) -> VfxDependencies {
        self.doc.dependencies()
    }

    pub fn refresh_issues(&mut self) {
        let mut issues = Vec::new();
        if let Err(err) = self.doc.validate() {
            issues.push(VfxIssue {
                code: "E160",
                msg: err.msg,
                fix: err.fix,
            });
        }
        for err in self.dependency_errors() {
            issues.push(VfxIssue {
                code: err.code,
                msg: err.msg,
                fix: err.fix,
            });
        }
        let features = self.project_features();
        if !features.iter().any(|f| f == "juice") {
            issues.push(VfxIssue {
                code: "E161",
                msg: "projeto sem capacidade juice para rodar vfx".into(),
                fix: "adicione features = [\"juice\"] no engine.toml".into(),
            });
        }
        self.issues = issues;
    }

    /// Validação usada antes de salvar/preview: E160 para dado inválido.
    pub fn validate(&self) -> Result<(), EngineError> {
        self.doc.validate()
    }

    /// Salva TOML atômico com revisão/conflito externo (E154).
    pub fn save(&mut self) -> Result<(), EngineError> {
        self.save_with(ConflictPolicy::Fail)
    }

    pub fn save_with(&mut self, policy: ConflictPolicy) -> Result<(), EngineError> {
        self.doc.validate()?;
        if policy == ConflictPolicy::Fail {
            let current = if self.path.is_file() {
                vfx_revision(&self.path).ok()
            } else {
                None
            };
            let expected = if self.revision.is_empty() {
                None
            } else {
                Some(self.revision.clone())
            };
            if current != expected {
                return Err(EngineError::new(
                    "E154",
                    format!(
                        "edição externa concorrente em vfx/{}.toml (revisão {} != {})",
                        self.name,
                        expected.as_deref().unwrap_or("novo"),
                        current.as_deref().unwrap_or("ausente")
                    ),
                    "recarregue o efeito para conciliar ou salve explicitamente com ConflictPolicy::Overwrite",
                )
                .at(self.path.display().to_string(), 0));
            }
        }
        let text = render_vfx(&self.doc)?;
        write_atomic(&self.path, text.as_bytes())?;
        self.revision = vfx_revision(&self.path)?;
        self.status = format!("salvo: vfx/{}.toml", self.name);
        self.refresh_issues();
        Ok(())
    }

    /// Recarrega do disco preservando edição externa e descartando histórico.
    pub fn reload_external(&mut self) -> Result<(), EngineError> {
        let name = self.name.clone();
        let fresh = Self::open(&self.root, &name)?;
        *self = fresh;
        Ok(())
    }

    // ---- Preview determinístico (mesmo runtime; disparo manual/loop) ----

    pub fn trigger_preview(&mut self) -> Result<(), EngineError> {
        self.doc.validate()?;
        self.preview.trigger()?;
        Ok(())
    }

    pub fn preview_reset(&mut self) {
        self.preview.reset();
    }

    pub fn preview_step(&mut self, dt: f32) -> PreviewFrame {
        self.preview.step(dt)
    }

    pub fn preview_frame(&self) -> PreviewFrame {
        self.preview.frame()
    }

    pub fn preview_frames(&mut self, steps: usize, dt: f32) -> Vec<PreviewFrame> {
        self.preview_reset();
        let _ = self.trigger_preview();
        (0..steps).map(|_| self.preview_step(dt)).collect()
    }

    pub fn set_preview_loop(&mut self, enabled: bool) {
        self.preview.set_loop(enabled);
    }

    pub fn preview_loop(&self) -> bool {
        self.preview.ticking_loop()
    }

    pub fn preview_cost(&self) -> juice::Cost {
        self.preview.cost()
    }

    pub fn preview_duration(&self) -> f32 {
        self.preview.duration_seconds()
    }

    pub fn affects_simulation(&self) -> bool {
        self.doc
            .screen
            .as_ref()
            .is_some_and(|s| s.effective_domain() == juice::TimeDomain::Simulation)
    }
}
