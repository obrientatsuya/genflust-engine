//! Scene document lifecycle: open/create (validate before publishing),
//! reload with diagnostics, atomic save/conflict policy, undo/redo history.
use std::path::Path;

use api::EngineError;
use cli::EngineConfig;

use super::scene_doc_types::{
    MAX_HISTORY, SceneDoc, normalize_rel, parse_doc, render_doc, revision_of_text, scene_err,
};
use crate::persist::ConflictPolicy;
use crate::save::write_atomic;
impl SceneDoc {
    /// Open the active scene declared in `engine.toml`; `None` for implicit
    /// main-only projects or when no scene file exists.
    pub fn open(root: &Path) -> Result<Option<Self>, EngineError> {
        let Ok(config) = EngineConfig::load(root) else {
            return Ok(None);
        };
        let Some(rel) = config.scene else {
            return Ok(None);
        };
        let path = root.join(&rel);
        if !path.is_file() {
            return Ok(None);
        }
        Self::load_path(root, &rel).map(Some)
    }

    /// Open a specific scene file relative to the project (validates before
    /// returning a document).
    pub fn open_rel(root: &Path, rel: &str) -> Result<Self, EngineError> {
        Self::load_path(root, rel)
    }

    /// Create a new textual scene under `scenes/<name>.toml` and validate it
    /// before publishing the file.
    pub fn create_named(root: &Path, name: &str) -> Result<Self, EngineError> {
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(scene_err(
                format!("invalid scene name: {name}"),
                "use lower_snake_case (a-z, 0-9, _)",
            ));
        }
        Self::create(root, &format!("scenes/{name}.toml"), name)
    }

    /// Create a new scene at a project-relative `.toml` path.
    pub fn create(root: &Path, rel: &str, name: &str) -> Result<Self, EngineError> {
        let rel = normalize_rel(rel)?;
        let path = root.join(&rel);
        if path.exists() {
            return Err(scene_err(
                format!("scene already exists: {rel}"),
                "open the existing scene instead of creating over it",
            ));
        }
        let mut doc = toml::map::Map::new();
        doc.insert("schema".into(), toml::Value::Integer(1));
        doc.insert("name".into(), toml::Value::String(name.to_string()));
        doc.insert("entities".into(), toml::Value::Array(Vec::new()));
        let doc = toml::Value::Table(doc);
        let errors = super::scene_doc_validate::diagnostics_for(root, &rel, &doc);
        if let Some(err) = errors.into_iter().next() {
            return Err(err);
        }
        let text = render_doc(&doc)?;
        write_atomic(&path, text.as_bytes())?;
        let revision = revision_of_text(&text);
        Ok(Self {
            root: root.to_path_buf(),
            path,
            rel,
            original_doc: doc.clone(),
            doc,
            original_text: text,
            disk_revision: revision,
            undo: Vec::new(),
            redo: Vec::new(),
        })
    }

    fn load_path(root: &Path, rel: &str) -> Result<Self, EngineError> {
        let rel = normalize_rel(rel)?;
        let path = root.join(&rel);
        let text = std::fs::read_to_string(&path).map_err(|e| {
            scene_err(
                format!("could not read {rel}: {e}"),
                "check file permissions",
            )
        })?;
        let doc = parse_doc(&text, &rel)?;
        let errors = super::scene_doc_validate::diagnostics_for(root, &rel, &doc);
        if let Some(err) = errors.into_iter().next() {
            return Err(err);
        }
        let revision = revision_of_text(&text);
        Ok(Self {
            root: root.to_path_buf(),
            path,
            rel,
            original_doc: doc.clone(),
            doc,
            original_text: text,
            disk_revision: revision,
            undo: Vec::new(),
            redo: Vec::new(),
        })
    }

    /// Re-read the scene from disk. Parse/validation failures keep the current
    /// document untouched and return the diagnostic (invalid scene never
    /// replaces a valid document). Returns true when the document changed.
    pub fn reload(&mut self) -> Result<bool, EngineError> {
        let text = std::fs::read_to_string(&self.path).map_err(|e| {
            scene_err(
                format!("could not read {}: {e}", self.rel),
                "check file permissions",
            )
        })?;
        let revision = revision_of_text(&text);
        if revision == self.disk_revision {
            return Ok(false);
        }
        let candidate = parse_doc(&text, &self.rel)?;
        let errors = super::scene_doc_validate::diagnostics_for(&self.root, &self.rel, &candidate);
        if let Some(err) = errors.into_iter().next() {
            return Err(err);
        }
        self.doc = candidate.clone();
        self.original_doc = candidate;
        self.original_text = text;
        self.disk_revision = revision;
        self.undo.clear();
        self.redo.clear();
        Ok(true)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn rel_path(&self) -> &str {
        &self.rel
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn scene_name(&self) -> String {
        self.doc
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("scene")
            .to_string()
    }

    pub fn revision(&self) -> &str {
        &self.disk_revision
    }

    pub fn is_dirty(&self) -> bool {
        self.doc != self.original_doc
    }

    pub fn doc_value(&self) -> &toml::Value {
        &self.doc
    }

    pub fn original_text(&self) -> &str {
        &self.original_text
    }

    pub fn rendered_text(&self) -> Result<String, EngineError> {
        render_doc(&self.doc)
    }

    pub fn diagnostics(&self) -> Vec<EngineError> {
        super::scene_doc_validate::diagnostics_for(&self.root, &self.rel, &self.doc)
    }

    pub fn validate(&self) -> Result<(), EngineError> {
        match self.diagnostics().into_iter().next() {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }

    /// Validate and write the scene atomically; fails on external edits (E154).
    pub fn save(&mut self) -> Result<(), EngineError> {
        self.save_with(ConflictPolicy::Fail)
    }

    /// Save with explicit conflict policy. A document with no semantic change
    /// is a byte-preserving no-op (comments/order are not rewritten).
    pub fn save_with(&mut self, policy: ConflictPolicy) -> Result<(), EngineError> {
        self.validate()?;
        if !self.is_dirty() {
            return Ok(());
        }
        let current = std::fs::read_to_string(&self.path).unwrap_or_default();
        let current_rev = revision_of_text(&current);
        if policy == ConflictPolicy::Fail && current_rev != self.disk_revision {
            return Err(EngineError::new(
                "E154",
                format!(
                    "concurrent external edit in {} (revision {} != {})",
                    self.rel, self.disk_revision, current_rev
                ),
                "reload the scene to reconcile an external change or save explicitly with ConflictPolicy::Overwrite",
            ));
        }
        let text = render_doc(&self.doc)?;
        write_atomic(&self.path, text.as_bytes())?;
        self.original_doc = self.doc.clone();
        self.original_text = text.clone();
        self.disk_revision = revision_of_text(&text);
        self.redo.clear();
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn history_depth(&self) -> usize {
        self.undo.len()
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        let current = std::mem::replace(&mut self.doc, previous);
        self.redo.push(current);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        let current = std::mem::replace(&mut self.doc, next);
        self.undo.push(current);
        true
    }

    /// Commit a candidate document after validation, pushing undo history.
    pub(crate) fn commit(&mut self, candidate: toml::Value) -> Result<(), EngineError> {
        let errors = super::scene_doc_validate::diagnostics_for(&self.root, &self.rel, &candidate);
        if let Some(err) = errors.into_iter().next() {
            return Err(err);
        }
        if candidate != self.doc {
            self.undo.push(self.doc.clone());
            if self.undo.len() > MAX_HISTORY {
                self.undo.remove(0);
            }
            self.redo.clear();
            self.doc = candidate;
        }
        Ok(())
    }
}
