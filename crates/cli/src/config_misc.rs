//! Configuration sections kept separate from EngineConfig (R1).
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ScriptConfig {
    #[serde(default = "default_script_memory_kib")]
    pub memory_limit_kib: usize,
}

impl Default for ScriptConfig {
    fn default() -> Self {
        Self {
            memory_limit_kib: default_script_memory_kib(),
        }
    }
}

fn default_script_memory_kib() -> usize {
    65_536
}

impl ScriptConfig {
    /// Bytes clamped to 64 KiB..1 GiB for the VM limit.
    pub fn memory_limit_bytes(&self) -> usize {
        self.memory_limit_kib
            .clamp(64, 1_048_576)
            .saturating_mul(1024)
    }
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
