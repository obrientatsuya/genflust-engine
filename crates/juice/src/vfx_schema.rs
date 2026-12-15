//! Schema TOML de efeito VFX (ENG-08-01/02/03): mesma fonte para editor,
//! check e runtime (`juice.fx`). VFX é parâmetro, nunca pixel.
use serde::{Deserialize, Serialize};

use crate::curve::Curve;

pub const VFX_SCHEMA: u32 = 1;
pub const MAX_EMITTERS: usize = 4;
pub const MAX_COUNT: u32 = 256;
pub const MAX_RATE: f32 = 240.0;
pub const MAX_PARTICLES: usize = 512;
pub const ALLOWED_TWEEN_PROPERTIES: &[&str] = &["x", "y", "hp", "speed", "scale"];
pub const MAX_GRADIENT_COLORS: usize = 8;

fn default_schema() -> u32 {
    VFX_SCHEMA
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    Point,
    Radial,
    Cone,
    Line,
    Circle,
}

impl Shape {
    pub fn label(self) -> &'static str {
        match self {
            Shape::Point => "point",
            Shape::Radial => "radial",
            Shape::Cone => "cone",
            Shape::Line => "line",
            Shape::Circle => "circle",
        }
    }

    pub fn all() -> [Shape; 5] {
        [
            Shape::Point,
            Shape::Radial,
            Shape::Cone,
            Shape::Line,
            Shape::Circle,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GradientPolicy {
    #[default]
    Step,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gradient {
    pub colors: Vec<u8>,
    pub policy: GradientPolicy,
}

impl Default for Gradient {
    fn default() -> Self {
        Self {
            colors: vec![11, 8],
            policy: GradientPolicy::Step,
        }
    }
}

impl Gradient {
    /// Amostra sempre um índice existente da paleta (política `step`).
    pub fn sample(&self, t: f32) -> u8 {
        if self.colors.is_empty() {
            return 7;
        }
        let t = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let last = self.colors.len() - 1;
        self.colors[((t * last as f32).round() as usize).min(last)]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Curves {
    pub size: Curve,
    pub alpha: Curve,
    pub speed: Curve,
}

impl Default for Curves {
    fn default() -> Self {
        Self {
            size: Curve::linear(2.0, 0.5),
            alpha: Curve::linear(1.0, 0.0),
            speed: Curve::linear(1.0, 0.25),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EmitterSpec {
    pub shape: Shape,
    pub burst: bool,
    pub continuous: bool,
    pub count: u32,
    pub rate: f32,
    pub duration: f32,
    pub loop_emission: bool,
    pub lifetime: [f32; 2],
    pub speed: [f32; 2],
    pub gravity: f32,
    pub direction: f32,
    pub spread: f32,
    pub rotation: [f32; 2],
    pub spin: [f32; 2],
    pub radius: f32,
    pub texture: Option<String>,
    pub delay: f32,
}

impl Default for EmitterSpec {
    fn default() -> Self {
        Self {
            shape: Shape::Radial,
            burst: true,
            continuous: false,
            count: 18,
            rate: 0.0,
            duration: 1.0,
            loop_emission: false,
            lifetime: [0.25, 0.4],
            speed: [18.0, 42.0],
            gravity: 90.0,
            direction: 0.0,
            spread: 360.0,
            rotation: [0.0, 0.0],
            spin: [0.0, 0.0],
            radius: 0.0,
            texture: None,
            delay: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenKind {
    Shake,
    Flash,
    Hitstop,
    SlowMo,
}

impl ScreenKind {
    pub fn label(self) -> &'static str {
        match self {
            ScreenKind::Shake => "shake",
            ScreenKind::Flash => "flash",
            ScreenKind::Hitstop => "hitstop",
            ScreenKind::SlowMo => "slow_mo",
        }
    }

    pub fn domain(self) -> TimeDomain {
        match self {
            ScreenKind::Shake | ScreenKind::Flash => TimeDomain::Presentation,
            ScreenKind::Hitstop | ScreenKind::SlowMo => TimeDomain::Simulation,
        }
    }

    pub fn all() -> [ScreenKind; 4] {
        [
            ScreenKind::Shake,
            ScreenKind::Flash,
            ScreenKind::Hitstop,
            ScreenKind::SlowMo,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeDomain {
    Presentation,
    Simulation,
}

impl TimeDomain {
    pub fn label(self) -> &'static str {
        match self {
            TimeDomain::Presentation => "presentation",
            TimeDomain::Simulation => "simulation",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreenSpec {
    pub kind: ScreenKind,
    pub amplitude: f32,
    pub duration: f32,
    pub domain: Option<TimeDomain>,
    pub color: Option<u8>,
    pub curve: Option<Curve>,
    pub delay: f32,
}

impl Default for ScreenSpec {
    fn default() -> Self {
        Self {
            kind: ScreenKind::Shake,
            amplitude: 3.0,
            duration: 0.2,
            domain: None,
            color: Some(7),
            curve: None,
            delay: 0.0,
        }
    }
}

impl ScreenSpec {
    pub fn effective_domain(&self) -> TimeDomain {
        self.domain.unwrap_or_else(|| self.kind.domain())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundSpec {
    pub name: String,
    pub volume: f32,
    pub delay: f32,
}

impl Default for SoundSpec {
    fn default() -> Self {
        Self {
            name: "hit".into(),
            volume: 0.8,
            delay: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TweenSpec {
    pub property: String,
    pub to: f64,
    pub duration: f32,
    pub ease: String,
    pub delay: f32,
}

impl Default for TweenSpec {
    fn default() -> Self {
        Self {
            property: "hp".into(),
            to: 0.0,
            duration: 0.3,
            ease: "out".into(),
            delay: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct VfxDoc {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub name: String,
    #[serde(default, rename = "emitter", alias = "emitters")]
    pub emitters: Vec<EmitterSpec>,
    pub screen: Option<ScreenSpec>,
    #[serde(default, rename = "sound", alias = "sounds")]
    pub sounds: Vec<SoundSpec>,
    pub tween: Option<TweenSpec>,
    pub curves: Curves,
    pub gradient: Gradient,
    #[serde(default)]
    pub seed: u64,
}
