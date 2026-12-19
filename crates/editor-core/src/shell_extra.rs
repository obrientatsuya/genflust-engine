//! Shell actions for creating/importing sprites and editing project settings
//! (resolution) without hand-editing files.
use std::path::Path;

use api::EngineError;
use cli::{EngineConfig, validate_resolution};

use crate::canvas::CanvasState;
use crate::document::{diagnose_references, validate_project};
use crate::import::ImportSummary;
use crate::persist::ConflictPolicy;
use crate::save::write_atomic;
use crate::session::EditSession;
use crate::shell::ShellState;
use crate::workspace::Workspace;

impl ShellState {
    /// Create a blank sprite (custom size/frames), save it to `assets/`, and
    /// switch the editor to it.
    pub fn new_sprite(
        &mut self,
        name: &str,
        width: u32,
        height: u32,
        frames: u32,
    ) -> Result<(), EngineError> {
        let mut session =
            EditSession::create_blank_frames(&self.root, name, width, height, frames)?;
        session.save()?;
        let status = format!("created {name}: {width}x{height}, {frames} frame(s)");
        self.adopt_session(session, status)
    }

    /// Import a PNG/PSD into a new sprite, save it, and switch to it.
    pub fn import_sprite(
        &mut self,
        name: &str,
        source: &Path,
        frames: u32,
    ) -> Result<ImportSummary, EngineError> {
        let (mut session, summary) =
            EditSession::create_imported_frames(&self.root, name, source, frames)?;
        session.save()?;
        let status = format!(
            "imported {name}: {}x{}, {} frame(s), +{} palette color(s)",
            summary.width, summary.height, summary.frames, summary.added_colors
        );
        self.adopt_session(session, status)?;
        Ok(summary)
    }

    /// Update `resolution = [w, h]` in `engine.toml`.
    pub fn set_project_resolution(&mut self, width: u32, height: u32) -> Result<(), EngineError> {
        validate_resolution(Some([width, height]))?;
        set_engine_toml_value(&self.root, "resolution", &format!("[{width}, {height}]"))?;
        EngineConfig::load(&self.root)?;
        self.status = format!("project resolution: {width}x{height}");
        self.last_error = None;
        Ok(())
    }

    pub fn project_resolution(&self) -> (u32, u32) {
        EngineConfig::load(&self.root)
            .map(|c| c.resolution())
            .unwrap_or((api::WIDTH as u32, api::HEIGHT as u32))
    }

    fn adopt_session(&mut self, session: EditSession, status: String) -> Result<(), EngineError> {
        validate_project(&self.root)?;
        let document = session.doc.clone();
        let workspace = Workspace::scan(&self.root)?;
        let diagnostics = diagnose_references(&self.root)?;
        self.canvas = CanvasState::with_viewport(document.width, document.height, 640, 320);
        self.session = session;
        self.document = document;
        self.workspace = workspace;
        self.diagnostics = diagnostics;
        self.status = status;
        self.last_error = None;
        Ok(())
    }

    /// Change one palette entry (undoable; save writes palette.txt).
    pub fn edit_color_rgb(&mut self, index: usize, r: u8, g: u8, b: u8) -> Result<(), EngineError> {
        let color = gfx::Rgba::rgb(r, g, b);
        self.session.edit_color(index, color)?;
        self.sync_from_session();
        self.status = format!("color {index:02}: #{r:02X}{g:02X}{b:02X} (save to persist)");
        self.last_error = None;
        Ok(())
    }

    /// Append a palette color slot (up to 255 colors).
    pub fn add_palette_color_rgb(&mut self, r: u8, g: u8, b: u8) -> Result<u8, EngineError> {
        let color = gfx::Rgba::rgb(r, g, b);
        let index = self.session.add_color(color)?;
        self.sync_from_session();
        self.status = format!("added color {index:02}: #{r:02X}{g:02X}{b:02X}");
        self.last_error = None;
        Ok(index)
    }

    /// Save with overwrite policy (used by explicit "Force save").
    pub fn save_overwrite(&mut self) -> Result<(), EngineError> {
        match self.session.save_with(ConflictPolicy::Overwrite) {
            Ok(()) => {
                self.sync_from_session();
                self.status = format!("saved: {}", self.document.name);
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

/// Replace or insert a top-level `key = value` line in `<root>/engine.toml`.
pub(crate) fn set_engine_toml_value(
    root: &Path,
    key: &str,
    value: &str,
) -> Result<(), EngineError> {
    let path = root.join("engine.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| {
        EngineError::new(
            "E020",
            format!("could not read {}: {e}", path.display()),
            "run from a project root with engine.toml",
        )
    })?;
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let assignment = format!("{key} = {value}");
    let found = lines.iter().position(|line| {
        let trimmed = line.trim_start();
        trimmed
            .strip_prefix(key)
            .is_some_and(|rest| rest.trim_start().starts_with('='))
    });
    if let Some(index) = found {
        lines[index] = assignment;
    } else {
        let insert_at = lines
            .iter()
            .position(|line| line.trim_start().starts_with('['))
            .unwrap_or(lines.len());
        lines.insert(insert_at, assignment);
    }
    let mut next = lines.join("\n");
    next.push('\n');
    write_atomic(&path, next.as_bytes())
}
