//! `engine.toml` (ENGINE_VISION2 §2.2: projeto mínimo). Fase 1: nome,
//! paleta e cena opcionais.

use std::collections::BTreeMap;
use std::path::Path;

use api::EngineError;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct EngineConfig {
    pub name: String,
    /// Internal render resolution `[width, height]` (default 320x180).
    pub resolution: Option<[u32; 2]>,
    /// Paleta em texto (`i hex` por linha, 32..255 cores). Opcional.
    pub palette: Option<String>,
    /// Cena TOML (`schema = 1`). Sem cena = cena implícita (só main.luau).
    pub scene: Option<String>,
    /// Capacidades exigidas pelo projeto (ENG-01-05-S03). Precisam existir no
    /// build; indisponível = erro com correção, nunca silêncio (R18).
    #[serde(default)]
    pub features: Vec<String>,
    /// Ações de input: nome (`lower_snake_case`) → teclas físicas.
    /// `input.down("jump")` resolve a ação; teclas cruas continuam válidas.
    #[serde(default)]
    pub input: BTreeMap<String, Vec<String>>,
    /// Plugins Luau habilitados (`plugins/<nome>/plugin.toml`).
    #[serde(default)]
    pub plugins: PluginsConfig,
    /// Retenção de snapshots em diretório (padrão 5).
    #[serde(default)]
    pub snapshot: SnapshotConfig,
    /// Buffer de rewind (checkpoint a cada N frames, orçamento de checkpoints).
    #[serde(default)]
    pub rewind: RewindConfig,
    /// Limites de playtest (softlock/vazamento).
    #[serde(default)]
    pub playtest: PlaytestConfig,
    /// Checkpoint Git automático em engine/auto após cycle ok (opt-out).
    #[serde(default)]
    pub auto: AutoConfig,
    /// Tarefa atual exibida por `engine status`/`resume` (opcional).
    #[serde(default)]
    pub task: Option<String>,
    /// Telemetria local opt-in (`engine telemetry on|off|export`).
    #[serde(default)]
    pub telemetry: TelemetryConfig,
}

#[derive(Debug, Default, Deserialize)]
pub struct TelemetryConfig {
    #[serde(default)]
    pub enabled: bool,
}

#[derive(Debug, Deserialize)]
pub struct AutoConfig {
    #[serde(default = "default_auto_checkpoint")]
    pub checkpoint: bool,
}

impl Default for AutoConfig {
    fn default() -> Self {
        Self {
            checkpoint: default_auto_checkpoint(),
        }
    }
}

fn default_auto_checkpoint() -> bool {
    true
}

#[derive(Debug, Default, Deserialize)]
pub struct PluginsConfig {
    #[serde(default)]
    pub enabled: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SnapshotConfig {
    #[serde(default = "default_snapshot_keep")]
    pub keep: usize,
}

impl Default for SnapshotConfig {
    fn default() -> Self {
        Self {
            keep: default_snapshot_keep(),
        }
    }
}

fn default_snapshot_keep() -> usize {
    5
}

#[derive(Debug, Deserialize)]
pub struct RewindConfig {
    #[serde(default = "default_rewind_every")]
    pub every: u64,
    #[serde(default = "default_rewind_max")]
    pub max_checkpoints: usize,
}

impl Default for RewindConfig {
    fn default() -> Self {
        Self {
            every: default_rewind_every(),
            max_checkpoints: default_rewind_max(),
        }
    }
}

fn default_rewind_every() -> u64 {
    5
}

fn default_rewind_max() -> usize {
    64
}

#[derive(Debug, Deserialize)]
pub struct PlaytestConfig {
    #[serde(default = "default_stall_frames")]
    pub stall_frames: u64,
    #[serde(default = "default_leak_limit")]
    pub leak_limit: usize,
    #[serde(default = "default_leak_growth")]
    pub leak_growth: usize,
}

impl Default for PlaytestConfig {
    fn default() -> Self {
        Self {
            stall_frames: default_stall_frames(),
            leak_limit: default_leak_limit(),
            leak_growth: default_leak_growth(),
        }
    }
}

fn default_stall_frames() -> u64 {
    600
}

fn default_leak_limit() -> usize {
    2000
}

fn default_leak_growth() -> usize {
    500
}

/// Capacidades previstas pelo doc (§3.3); nomes fora disso são erro.
pub const KNOWN_FEATURES: &[&str] = &[
    "window",
    "audio",
    "physics",
    "animation",
    "tilemap",
    "juice",
    "mcp",
    "live",
    "editor",
];

impl EngineConfig {
    /// Valida as capacidades declaradas contra a distribuição atual.
    pub fn validate_features(&self, available: &[&str]) -> Result<(), EngineError> {
        for f in &self.features {
            if !KNOWN_FEATURES.contains(&f.as_str()) {
                return Err(EngineError::new(
                    "E024",
                    format!("capacidade desconhecida: {f}"),
                    format!("use uma de: {}", KNOWN_FEATURES.join(", ")),
                )
                .at("engine.toml", 0));
            }
            if !available.contains(&f.as_str()) {
                return Err(EngineError::new(
                    "E025",
                    format!("capacidade indisponível nesta distribuição: {f}"),
                    format!("remova \"{f}\" de features ou rode um build com a feature {f}"),
                )
                .at("engine.toml", 0));
            }
        }
        Ok(())
    }
}

impl EngineConfig {
    pub fn load(root: &Path) -> Result<Self, EngineError> {
        let path = root.join("engine.toml");
        let text = std::fs::read_to_string(&path).map_err(|e| {
            EngineError::new(
                "E020",
                format!("não consegui ler {}: {e}", path.display()),
                "rode engine new <nome> ou crie engine.toml com name = \"...\"",
            )
        })?;
        let cfg: EngineConfig = toml::from_str(&text).map_err(|e| {
            EngineError::new(
                "E021",
                format!("engine.toml inválido: {e}"),
                "confira o schema: name = \"...\", palette/scene opcionais",
            )
        })?;
        if cfg.name.trim().is_empty() {
            return Err(EngineError::new(
                "E022",
                "engine.toml sem name",
                "adicione name = \"nome-do-projeto\"",
            ));
        }
        validate_input(&cfg.input)?;
        validate_resolution(cfg.resolution)?;
        Ok(cfg)
    }

    /// Project framebuffer size (default 320x180).
    pub fn resolution(&self) -> (u32, u32) {
        validate_resolution(self.resolution).unwrap_or((api::WIDTH as u32, api::HEIGHT as u32))
    }
}

/// Validates `resolution = [width, height]` (8..=4096, max 4M pixels).
pub fn validate_resolution(resolution: Option<[u32; 2]>) -> Result<(u32, u32), EngineError> {
    let [width, height] = resolution.unwrap_or([api::WIDTH as u32, api::HEIGHT as u32]);
    let pixels = u64::from(width) * u64::from(height);
    if !(8..=4096).contains(&width)
        || !(8..=4096).contains(&height)
        || !(1..=4_000_000).contains(&pixels)
    {
        return Err(EngineError::new(
            "E026",
            format!("invalid resolution {width}x{height} (use 8..4096 and <= 4M pixels)"),
            "set resolution = [width, height] in engine.toml, e.g. resolution = [480, 270]",
        )
        .at("engine.toml", 0));
    }
    Ok((width, height))
}

/// Ações de input: nome `lower_snake_case` e ao menos uma tecla não vazia.
fn validate_input(input: &BTreeMap<String, Vec<String>>) -> Result<(), EngineError> {
    for (action, keys) in input {
        if !is_action_name(action) {
            return Err(EngineError::new(
                "E028",
                format!("ação de input inválida: {action}"),
                "use lower_snake_case (a-z, 0-9, _) começando com letra",
            )
            .at("engine.toml", 0));
        }
        if keys.is_empty() {
            return Err(EngineError::new(
                "E028",
                format!("ação de input sem teclas: {action}"),
                "declare ao menos uma tecla, ex.: jump = [\"space\"]",
            )
            .at("engine.toml", 0));
        }
        if keys.iter().any(|key| key.trim().is_empty()) {
            return Err(EngineError::new(
                "E028",
                format!("tecla vazia na ação {action}"),
                "remova a string vazia da lista de teclas",
            )
            .at("engine.toml", 0));
        }
    }
    Ok(())
}

fn is_action_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::is_action_name;

    #[test]
    fn action_names_are_lower_snake_case() {
        assert!(is_action_name("jump"));
        assert!(is_action_name("move_left2"));
        assert!(!is_action_name("Jump"));
        assert!(!is_action_name("1jump"));
        assert!(!is_action_name(""));
        assert!(!is_action_name("jump-now"));
    }
}
