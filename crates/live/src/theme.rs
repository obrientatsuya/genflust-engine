//! Temas TOML do Live View (ENG-08-04-S03): cores semânticas fixas em índices
//! 0..31, fonte bitmap e intensidade; campos inválidos/ausentes caem em
//! fallback legível e são reportados como warnings.
use std::path::Path;

use api::EngineError;
use serde::Deserialize;

pub const PALETTE_SIZE: u8 = 32;
pub const FONTS: &[&str] = &["bitmap_5x7", "compact_3x5"];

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
    /// 0 = mínimo movimento, 3 = máximo; efeitos continuam ≤400ms.
    pub intensity: u8,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            name: "default".into(),
            bg: 0,
            surface: 1,
            frame: 7,
            text: 7,
            muted: 6,
            accent: 12,
            ok: 11,
            error: 8,
            change: 10,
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
    /// Resolve nome embutido ou caminho TOML; warnings ficam disponíveis em
    /// `load_report`. Mantém a assinatura usada pelo CLI/testes.
    pub fn resolve(root: &Path, name: &str) -> Result<Self, EngineError> {
        Self::load_report(root, name).map(|(theme, _)| theme)
    }

    pub fn builtin(name: &str) -> Result<Self, EngineError> {
        Self::resolve(Path::new("."), name)
    }

    /// Carrega tema + warnings de campos inválidos/ausentes (fallback válido).
    pub fn load_report(root: &Path, name: &str) -> Result<(Self, Vec<String>), EngineError> {
        match name {
            "default" => Ok((Self::default(), Vec::new())),
            "neon" => Ok((
                Self {
                    name: "neon".into(),
                    frame: 13,
                    accent: 13,
                    ..Self::default()
                },
                Vec::new(),
            )),
            "high_contrast" | "high-contrast" | "accessible" => Ok((
                Self {
                    name: "high_contrast".into(),
                    bg: 0,
                    surface: 0,
                    frame: 15,
                    text: 7,
                    muted: 7,
                    accent: 10,
                    ok: 11,
                    error: 8,
                    change: 10,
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
                        format!("não consegui ler tema {}: {e}", path.display()),
                        "use --theme default|neon|high_contrast ou um arquivo .toml válido",
                    )
                })?;
                let table: toml::Table = toml::from_str(&text).map_err(|e| {
                    EngineError::new(
                        "E145",
                        format!("tema inválido: {e}"),
                        "defina cores 0..31, font bitmap_5x7|compact_3x5 e intensity 0..3",
                    )
                    .at(path.display().to_string(), 0)
                })?;
                Ok(parse_theme(&table))
            }
            other => Err(EngineError::new(
                "E145",
                format!("tema desconhecido: {other}"),
                "use --theme default|neon|high_contrast|accessible ou um arquivo .toml",
            )),
        }
    }

    pub fn validate(&self) -> Result<(), EngineError> {
        for (key, color) in self.colors() {
            if color >= PALETTE_SIZE {
                return Err(EngineError::new(
                    "E145",
                    format!("cor {key}={color} fora da paleta 0..31"),
                    "use índices entre 0 e 31 na paleta indexada",
                ));
            }
        }
        if !FONTS.contains(&self.font.as_str()) {
            return Err(EngineError::new(
                "E145",
                format!("fonte desconhecida: {}", self.font),
                "use bitmap_5x7 ou compact_3x5",
            ));
        }
        if self.intensity > 3 {
            return Err(EngineError::new(
                "E145",
                "intensity fora de 0..3",
                "use 0 (calmo) a 3 (máximo)",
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

    /// Contraste relativo (WCAG simplificado) entre cor semântica e fundo.
    pub fn contrast_ratio(&self, color: u8) -> f32 {
        let fg = gfx::PALETTE_PICO8[(color.min(31)) as usize];
        let bg = gfx::PALETTE_PICO8[(self.bg.min(31)) as usize];
        let lum = |c: gfx::Rgba| {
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
            if ratio < 2.0 {
                out.push(format!(
                    "contraste baixo em {key} (índice {color}, {ratio:.2}:1); use --theme high_contrast"
                ));
            }
        }
        out
    }
}

fn parse_theme(table: &toml::Table) -> (Theme, Vec<String>) {
    let mut theme = Theme::default();
    let mut warnings = Vec::new();
    let known = [
        "name",
        "bg",
        "surface",
        "frame",
        "text",
        "muted",
        "accent",
        "ok",
        "error",
        "change",
        "new",
        "font",
        "intensity",
    ];
    for key in table.keys() {
        if !known.contains(&key.as_str()) {
            warnings.push(format!("campo desconhecido ignorado: {key}"));
        }
    }
    if let Some(v) = table.get("name").and_then(|v| v.as_str()) {
        theme.name = v.to_string();
    }
    for (key, slot) in [
        ("bg", &mut theme.bg),
        ("surface", &mut theme.surface),
        ("frame", &mut theme.frame),
        ("text", &mut theme.text),
        ("muted", &mut theme.muted),
        ("accent", &mut theme.accent),
        ("ok", &mut theme.ok),
        ("error", &mut theme.error),
        ("change", &mut theme.change),
        ("new", &mut theme.new),
    ] {
        match table.get(key) {
            Some(value) => match value.as_integer() {
                Some(i) if (0..32).contains(&i) => *slot = i as u8,
                Some(i) => warnings.push(format!("{key}={i} fora de 0..31; usando {}", *slot)),
                None => warnings.push(format!("{key} não é inteiro; usando {}", *slot)),
            },
            None => warnings.push(format!("campo ausente: {key}; usando {}", *slot)),
        }
    }
    if let Some(v) = table.get("font") {
        match v.as_str() {
            Some(font) if FONTS.contains(&font) => theme.font = font.to_string(),
            Some(font) => warnings.push(format!("font inválida '{font}'; usando bitmap_5x7")),
            None => warnings.push("font não é texto; usando bitmap_5x7".into()),
        }
    }
    if let Some(v) = table.get("intensity") {
        match v.as_integer() {
            Some(i) if (0..=3).contains(&i) => theme.intensity = i as u8,
            Some(i) => warnings.push(format!("intensity={i} fora de 0..3; usando 2")),
            None => warnings.push("intensity não é inteiro; usando 2".into()),
        }
    }
    warnings.extend(theme.contrast_warnings());
    (theme, warnings)
}
