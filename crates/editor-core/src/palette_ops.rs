//! Palette edits, ramps and remapping. Changing a color definition is
//! distinct from remapping pixel indices; every change is undoable.
use api::EngineError;
use assets::Ramp;
use gfx::{Palette, Rgba};

use crate::session::EditSession;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeScope {
    pub kind: &'static str,
    pub colors_changed: usize,
    pub pixels_changed: usize,
    pub frames_affected: usize,
    pub layers_affected: usize,
    pub dropped: Vec<(u8, usize)>,
}

fn pal_err(msg: impl Into<String>, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

impl EditSession {
    /// Change one palette entry; pixel indices are preserved.
    pub fn edit_color(&mut self, index: usize, color: Rgba) -> Result<ChangeScope, EngineError> {
        if index >= self.doc.palette.len() {
            return Err(pal_err(
                format!("invalid palette index: {index}"),
                "use an index inside the current palette",
            ));
        }
        let changed = self.doc.palette.colors[index] != color;
        self.edit("edit palette colour", move |s| {
            s.doc.palette.colors[index] = color;
            Ok(())
        })?;
        self.palette_dirty |= changed;
        let scope = ChangeScope {
            kind: "palette_entry",
            colors_changed: usize::from(changed),
            pixels_changed: 0,
            frames_affected: 0,
            layers_affected: 0,
            dropped: Vec::new(),
        };
        self.last_scope = Some(scope.clone());
        Ok(scope)
    }

    /// Append a new color slot (up to 255 total) and return its index.
    pub fn add_color(&mut self, color: Rgba) -> Result<u8, EngineError> {
        if let Some(existing) = self.doc.palette.exact_index(color) {
            return Ok(existing);
        }
        let mut palette = self.doc.palette.clone();
        let index = palette.add_color(color)?;
        self.edit("add palette colour", move |s| {
            s.doc.palette = palette;
            Ok(())
        })?;
        self.palette_dirty = true;
        let scope = ChangeScope {
            kind: "palette_add",
            colors_changed: 1,
            pixels_changed: 0,
            frames_affected: 0,
            layers_affected: 0,
            dropped: Vec::new(),
        };
        self.last_scope = Some(scope);
        Ok(index)
    }

    /// Replace the whole palette definitions (keeps every pixel index).
    pub fn swap_palette(&mut self, palette: Palette) -> Result<ChangeScope, EngineError> {
        let len = self.doc.palette.len().max(palette.len());
        let changed = (0..len)
            .filter(|&i| self.doc.palette.colors.get(i) != palette.colors.get(i))
            .count();
        if changed == 0 {
            return Ok(ChangeScope {
                kind: "palette_swap",
                colors_changed: 0,
                pixels_changed: 0,
                frames_affected: 0,
                layers_affected: 0,
                dropped: Vec::new(),
            });
        }
        if self.doc.palette.len() > palette.len()
            && self
                .frames
                .iter()
                .flatten()
                .flatten()
                .any(|&p| p != api::TRANSPARENT && p as usize >= palette.len())
        {
            return Err(pal_err(
                "swap palette would drop indices still used by pixels",
                "remap pixels first or keep at least the used palette entries",
            ));
        }
        self.edit("swap palette", move |s| {
            s.doc.palette = palette;
            Ok(())
        })?;
        self.palette_dirty = true;
        let scope = ChangeScope {
            kind: "palette_swap",
            colors_changed: changed,
            pixels_changed: 0,
            frames_affected: 0,
            layers_affected: 0,
            dropped: Vec::new(),
        };
        self.last_scope = Some(scope.clone());
        Ok(scope)
    }

    pub fn add_ramp(&mut self, name: &str, colors: Vec<u8>) -> Result<(), EngineError> {
        if !assets::valid_name(name) || name.is_empty() {
            return Err(pal_err(
                format!("invalid ramp name: {name:?}"),
                "use lower_snake_case without spaces",
            ));
        }
        if self.doc.meta.ramps.iter().any(|r| r.name == name) {
            return Err(pal_err(
                format!("duplicate ramp: {name}"),
                "choose another name or edit the existing ramp",
            ));
        }
        validate_ramp_colors(&colors, self.doc.palette.len())?;
        let owned = name.to_string();
        self.edit("add ramp", move |s| {
            s.doc.meta.ramps.push(Ramp {
                name: owned,
                colors,
            });
            Ok(())
        })
    }

    pub fn set_ramp_colors(&mut self, name: &str, colors: Vec<u8>) -> Result<(), EngineError> {
        validate_ramp_colors(&colors, self.doc.palette.len())?;
        let index = self
            .doc
            .meta
            .ramps
            .iter()
            .position(|r| r.name == name)
            .ok_or_else(|| pal_err(format!("ramp not found: {name}"), "use an existing ramp"))?;
        self.edit("edit ramp", move |s| {
            s.doc.meta.ramps[index].colors = colors;
            Ok(())
        })
    }

    pub fn remove_ramp(&mut self, name: &str) -> Result<(), EngineError> {
        let index = self
            .doc
            .meta
            .ramps
            .iter()
            .position(|r| r.name == name)
            .ok_or_else(|| pal_err(format!("ramp not found: {name}"), "use an existing ramp"))?;
        self.edit("remove ramp", move |s| {
            s.doc.meta.ramps.remove(index);
            Ok(())
        })
    }
}

fn validate_ramp_colors(colors: &[u8], palette_len: usize) -> Result<(), EngineError> {
    if colors.is_empty() || colors.iter().any(|&c| c as usize >= palette_len) {
        return Err(pal_err(
            "ramp needs colours inside the current palette and cannot be empty",
            "use existing palette indices",
        ));
    }
    Ok(())
}

/// Serialize the palette in the same text format accepted by `Palette::load`.
pub fn render_palette(palette: &Palette) -> String {
    let mut out = String::new();
    for (index, color) in palette.colors.iter().enumerate() {
        out.push_str(&format!(
            "{index} {:02x}{:02x}{:02x}\n",
            color.r, color.g, color.b
        ));
    }
    out
}
