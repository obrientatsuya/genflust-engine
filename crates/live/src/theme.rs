//! Temas do Live View (ENGINE_VISION2 §7.2): cores semânticas fixas em
//! índices da paleta 0..31; `--calm` reduz movimento; tema TOML plugável.

use std::path::Path;

use api::EngineError;
use serde::Deserialize;

pub const PALETTE_SIZE: u8 = 32;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Theme {
    #[serde(default = "default_name")]
    pub name: String,
    #[serde(default = "default_bg")]
    pub bg: u8,
    #[serde(default = "default_frame")]
    pub frame: u8,
    #[serde(default = "default_ok")]
    pub ok: u8,
    #[serde(default = "default_error")]
    pub error: u8,
    #[serde(default = "default_change")]
    pub change: u8,
    #[serde(default = "default_new")]
    pub new: u8,
}

fn default_name() -> String {
    "default".into()
}
fn default_bg() -> u8 {
    0
}
fn default_frame() -> u8 {
    7
}
fn default_ok() -> u8 {
    11
}
fn default_error() -> u8 {
    8
}
fn default_change() -> u8 {
    10
}
fn default_new() -> u8 {
    12
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            name: "default".into(),
            bg: default_bg(),
            frame: default_frame(),
            ok: default_ok(),
            error: default_error(),
            change: default_change(),
            new: default_new(),
        }
    }
}

impl Theme {
    /// Temas embutidos (determinísticos, sem IO) ou caminho `.toml` relativo.
    pub fn resolve(root: &Path, name: &str) -> Result<Self, EngineError> {
        let value = match name {
            "default" => Self::default(),
            "neon" => Self {
                name: "neon".into(),
                bg: 0,
                frame: 13,
                ..Self::default()
            },
            "high_contrast" | "high-contrast" => Self {
                name: "high_contrast".into(),
                bg: 0,
                frame: 15,
                ..Self::default()
            },
            other if other.ends_with(".toml") || other.contains('/') || other.contains('\\') => {
                let path = if Path::new(other).is_absolute() {
                    Path::new(other).to_path_buf()
                } else {
                    root.join(other)
                };
                let text = std::fs::read_to_string(&path).map_err(|e| {
                    EngineError::new(
                        "E145",
                        format!("não consegui ler tema {}: {e}", path.display()),
                        "use --theme default|neon|high_contrast ou um arquivo .toml válido",
                    )
                })?;
                toml::from_str(&text).map_err(|e| {
                    EngineError::new(
                        "E145",
                        format!("tema inválido: {e}"),
                        "defina bg/frame/ok/error/change/new como índices 0..31",
                    )
                    .at(path.display().to_string(), 0)
                })?
            }
            other => {
                return Err(EngineError::new(
                    "E145",
                    format!("tema desconhecido: {other}"),
                    "use --theme default|neon|high_contrast ou um arquivo .toml",
                ));
            }
        };
        value.validate()?;
        Ok(value)
    }

    pub fn builtin(name: &str) -> Result<Self, EngineError> {
        Self::resolve(Path::new("."), name)
    }

    pub fn validate(&self) -> Result<(), EngineError> {
        for (key, color) in [
            ("bg", self.bg),
            ("frame", self.frame),
            ("ok", self.ok),
            ("error", self.error),
            ("change", self.change),
            ("new", self.new),
        ] {
            if color >= PALETTE_SIZE {
                return Err(EngineError::new(
                    "E145",
                    format!("cor {key}={color} fora da paleta 0..31"),
                    "use índices entre 0 e 31 na paleta indexada",
                ));
            }
        }
        Ok(())
    }

    pub fn color(&self, role: Role) -> u8 {
        match role {
            Role::Ok => self.ok,
            Role::Error => self.error,
            Role::Change => self.change,
            Role::New => self.new,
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
