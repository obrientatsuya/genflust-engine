//! Metadata stored inside `.pak` (`pak.toml`): engine/Luau/API versions,
//! capabilities enabled at build, target/profile and deterministic source
//! hash. Runtime rejects incompatible VM/API versions with E176.
use api::EngineError;
use serde::{Deserialize, Serialize};

pub const PAK_META_SCHEMA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PakMeta {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub engine_version: String,
    pub luau_version: String,
    pub target: String,
    pub profile: String,
    pub features: Vec<String>,
    pub modules: Vec<String>,
    pub api_version: String,
    pub scene_schema: u32,
    pub source_hash: String,
}

fn default_schema() -> u32 {
    PAK_META_SCHEMA
}

impl PakMeta {
    pub fn parse(text: &str) -> Result<Self, EngineError> {
        let meta: PakMeta = toml::from_str(text).map_err(|e| {
            EngineError::new(
                "E179",
                format!("pak.toml inválido: {e}"),
                "reconstrua o pak com engine build",
            )
        })?;
        if meta.schema != PAK_META_SCHEMA {
            return Err(EngineError::new(
                "E176",
                format!(
                    "pak schema {} incompatível (esperado {PAK_META_SCHEMA})",
                    meta.schema
                ),
                "reconstrua o pak com este engine build",
            ));
        }
        Ok(meta)
    }

    pub fn render(&self) -> Result<String, EngineError> {
        toml::to_string(self).map_err(|e| {
            EngineError::new(
                "E179",
                format!("não consegui serializar pak.toml: {e}"),
                "erro interno do build",
            )
        })
    }

    /// Rejects a pak built with another Luau VM or API version (E176).
    pub fn check_compatible(&self, runtime_luau: &str) -> Result<(), EngineError> {
        if self.luau_version != runtime_luau {
            return Err(EngineError::new(
                "E176",
                format!(
                    "bytecode do pak foi compilado para {} mas este engine roda {}",
                    self.luau_version, runtime_luau
                ),
                "reconstrua o jogo com engine build usando este mesmo binário",
            ));
        }
        if self.api_version != schema::ENGINE_API_VERSION.to_string() {
            return Err(EngineError::new(
                "E176",
                format!(
                    "pak exige API {} (engine atual {})",
                    self.api_version,
                    schema::ENGINE_API_VERSION
                ),
                "reconstrua o jogo com engine build usando este mesmo binário",
            ));
        }
        if self.scene_schema != schema::SCENE_SCHEMA {
            return Err(EngineError::new(
                "E176",
                format!(
                    "pak usa scene schema {} (engine atual {})",
                    self.scene_schema,
                    schema::SCENE_SCHEMA
                ),
                "reconstrua o jogo com engine build usando este mesmo binário",
            ));
        }
        Ok(())
    }
}
