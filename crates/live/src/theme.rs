//! Live View themes (TOML): semantic colours are palette indices 0..31 with
//! bitmap font and intensity. Invalid/missing fields fall back to a legible
//! value and are reported as structured warnings.
use std::path::Path;

// Seam do contrato UI (secao 3): testes leem a tabela de 32 indices.
pub use crate::palette::{LIVE_PALETTE, live_palette};
use crate::theme_parse::parse_theme;
use api::EngineError;
use gfx::Rgba;
use serde::Deserialize;

pub const PALETTE_SIZE: u8 = 32;
pub const FONTS: &[&str] = &["bitmap_5x7", "compact_3x5"];
/// Piso AA (WCAG 2.x) para texto de estado sobre o bg do tema.
const MIN_CONTRAST: f32 = 4.5;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Theme {
    pub name: String,
    pub bg: u8,
    pub surface: u8,
    pub frame: u8,
    pub text: u8,
    pub muted: u8,
    pub accent: u8,
    pub ok: u8,
    pub error: u8,
    pub change: u8,
    pub new: u8,
    pub font: String,
    /// 0 = minimum motion, 3 = maximum; effects stay <= 400ms.
    pub intensity: u8,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            name: "default".into(),
            bg: 0,
            surface: 1,
            frame: 14,
            text: 5,
            muted: 6,
            accent: 28,
            ok: 11,
            error: 8,
            change: 9,
            new: 12,
            font: "bitmap_5x7".into(),
            intensity: 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Ok,
    Error,
    Change,
    New,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Ok => "ok",
            Role::Error => "error",
            Role::Change => "change",
            Role::New => "new",
        }
    }
}

impl Theme {
    pub fn resolve(root: &Path, name: &str) -> Result<Self, EngineError> {
        Self::load_report(root, name).map(|(theme, _)| theme)
    }

    pub fn builtin(name: &str) -> Result<Self, EngineError> {
        Self::resolve(Path::new("."), name)
    }

    /// Load a theme plus warnings for invalid/missing fields (legible fallback).
    pub fn load_report(root: &Path, name: &str) -> Result<(Self, Vec<String>), EngineError> {
        match name {
            "default" => Ok((Self::default(), Vec::new())),
            // Compatibility names kept for scripts; visually monochrome paper.
            "neon" => Ok((
                Self {
                    name: "neon".into(),
                    bg: 0,
                    surface: 1,
                    frame: 14,
                    text: 5,
                    muted: 6,
                    accent: 28,
                    ok: 11,
                    error: 8,
                    change: 9,
                    new: 12,
                    intensity: 2,
                    ..Self::default()
                },
                Vec::new(),
            )),
            "stream" | "synthwave" => Ok((
                Self {
                    name: "stream".into(),
                    bg: 0,
                    surface: 1,
                    frame: 14,
                    text: 5,
                    muted: 6,
                    accent: 28,
                    ok: 11,
                    error: 8,
                    change: 9,
                    new: 12,
                    intensity: 2,
                    ..Self::default()
                },
                Vec::new(),
            )),
            "high_contrast" | "high-contrast" | "accessible" => Ok((
                Self {
                    name: "high_contrast".into(),
                    bg: 0,
                    surface: 16,
                    frame: 15,
                    text: 15,
                    muted: 23,
                    accent: 12,
                    ok: 11,
                    error: 8,
                    change: 9,
                    new: 12,
                    font: "bitmap_5x7".into(),
                    intensity: 1,
                },
                Vec::new(),
            )),
            other if other.ends_with(".toml") || other.contains('/') || other.contains('\\') => {
                let path = if Path::new(other).is_absolute() {
                    Path::new(other).to_path_buf()
                } else {
                    root.join(other)
                };
                let text = std::fs::read_to_string(&path).map_err(|e| {
                    EngineError::new(
                        "E145",
                        format!("could not read theme {}: {e}", path.display()),
                        "use --theme default|neon|high_contrast or a valid .toml file",
                    )
                })?;
                let table: toml::Table = toml::from_str(&text).map_err(|e| {
                    EngineError::new(
                        "E145",
                        format!("invalid theme: {e}"),
                        "define colours 0..31, font bitmap_5x7|compact_3x5 and intensity 0..3",
                    )
                    .at(path.display().to_string(), 0)
                })?;
                Ok(parse_theme(&table))
            }
            other => Err(EngineError::new(
                "E145",
                format!("unknown theme: {other}"),
                "use --theme default|neon|high_contrast|accessible or a .toml file",
            )),
        }
    }

    pub fn validate(&self) -> Result<(), EngineError> {
        for (key, color) in self.colors() {
            if color >= PALETTE_SIZE {
                return Err(EngineError::new(
                    "E145",
                    format!("colour {key}={color} outside palette 0..31"),
                    "use indices between 0 and 31 in the indexed palette",
                ));
            }
        }
        if !FONTS.contains(&self.font.as_str()) {
            return Err(EngineError::new(
                "E145",
                format!("unknown font: {}", self.font),
                "use bitmap_5x7 or compact_3x5",
            ));
        }
        if self.intensity > 3 {
            return Err(EngineError::new(
                "E145",
                "intensity outside 0..3",
                "use 0 (calm) to 3 (maximum)",
            ));
        }
        Ok(())
    }

    pub fn colors(&self) -> [(&'static str, u8); 10] {
        [
            ("bg", self.bg),
            ("surface", self.surface),
            ("frame", self.frame),
            ("text", self.text),
            ("muted", self.muted),
            ("accent", self.accent),
            ("ok", self.ok),
            ("error", self.error),
            ("change", self.change),
            ("new", self.new),
        ]
    }

    pub fn color(&self, role: Role) -> u8 {
        match role {
            Role::Ok => self.ok,
            Role::Error => self.error,
            Role::Change => self.change,
            Role::New => self.new,
        }
    }

    pub fn cycle_roles(roles: &[Role]) -> Role {
        roles[0]
    }

    /// Relative contrast (simplified WCAG) between a semantic colour and bg.
    pub fn contrast_ratio(&self, color: u8) -> f32 {
        let fg = LIVE_PALETTE[(color.min(31)) as usize];
        let bg = LIVE_PALETTE[(self.bg.min(31)) as usize];
        let lum = |c: Rgba| {
            let channel = |v: u8| {
                let s = f32::from(v) / 255.0;
                if s <= 0.03928 {
                    s / 12.92
                } else {
                    ((s + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
        };
        let (a, b) = (lum(fg), lum(bg));
        ((a.max(b) + 0.05) / (a.min(b) + 0.05)).max(1.0)
    }

    pub fn contrast_warnings(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (key, color) in [
            ("ok", self.ok),
            ("error", self.error),
            ("change", self.change),
            ("new", self.new),
            ("text", self.text),
        ] {
            let ratio = self.contrast_ratio(color);
            if ratio < MIN_CONTRAST {
                out.push(format!(
                    "low contrast on {key} (index {color}, {ratio:.2}:1); use --theme high_contrast"
                ));
            }
        }
        out
    }
}
