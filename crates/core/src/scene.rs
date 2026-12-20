//! Cena (ENGINE_VISION2 §3.7): TOML com `schema = 1` e `[[entities]]`.
//! A cena é dados: preset resolve defaults, overrides vêm do arquivo e a
//! validação acontece ANTES de qualquer mutação do mundo.

use std::collections::BTreeMap;
use std::path::Path;

use api::EngineError;
use ecs::{PropValue, RemovePolicy};
use serde::Deserialize;

use crate::presets::preset;

#[path = "scene_mount.rs"]
mod mount;

/// Entidade declarada na cena (chave local, tags, componentes).
#[derive(Debug, Deserialize)]
pub struct SceneEntity {
    pub key: String,
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub components: SceneComponents,
    #[serde(default)]
    pub controller: Option<SceneController>,
    /// Logical kit references (owner/target/equipped/...). Never spatial.
    #[serde(default)]
    pub references: BTreeMap<String, String>,
    /// Declared controller message routes: name, target key and scalar payload.
    #[serde(default)]
    pub messages: Vec<SceneMessage>,
    #[serde(default)]
    pub sockets: BTreeMap<String, [math::Fixed; 2]>,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub socket: Option<String>,
    #[serde(default)]
    pub attach_align: bool,
    #[serde(default)]
    pub remove_policy: Option<RemovePolicy>,
}

/// A declared message route from an entity/controller to a scene target.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SceneMessage {
    pub name: String,
    pub target: String,
    #[serde(default)]
    pub payload: BTreeMap<String, PropValue>,
}

#[derive(Debug, Default, Deserialize)]
pub struct SceneComponents {
    pub transform: Option<SceneTransform>,
    pub sprite: Option<SceneSprite>,
    pub velocity: Option<SceneVelocity>,
    pub collider: Option<SceneCollider>,
    #[serde(default)]
    pub audio_source: Option<SceneAudioSource>,
    #[serde(default)]
    pub props: BTreeMap<String, PropValue>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SceneAudioSource {
    pub sound: String,
    #[serde(default = "default_audio_volume")]
    pub volume: f32,
    #[serde(default = "default_audio_channel")]
    pub channel: String,
}

fn default_audio_volume() -> f32 {
    1.0
}

fn default_audio_channel() -> String {
    "sfx".into()
}

#[derive(Debug, Default, Deserialize)]
pub struct SceneVelocity {
    #[serde(default)]
    pub vx: math::Fixed,
    #[serde(default)]
    pub vy: math::Fixed,
}

#[derive(Debug, Deserialize)]
pub struct SceneTransform {
    #[serde(default)]
    pub x: math::Fixed,
    #[serde(default)]
    pub y: math::Fixed,
}

#[derive(Debug, Deserialize)]
pub struct SceneSprite {
    pub asset: String,
}

#[derive(Debug, Deserialize)]
pub struct SceneCollider {
    pub w: math::Fixed,
    pub h: math::Fixed,
    #[serde(default)]
    pub solid: bool,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct SceneController {
    pub module: String,
    #[serde(default)]
    pub events: Vec<String>,
    /// Serializable initial controller state (applied as entity props on mount).
    #[serde(default)]
    pub state: BTreeMap<String, PropValue>,
}

/// Cena completa, pronta para montar no mundo.
#[derive(Debug, Deserialize)]
pub struct Scene {
    #[serde(default = "default_schema")]
    pub schema: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub entities: Vec<SceneEntity>,
}

fn default_schema() -> u32 {
    1
}

impl Scene {
    /// Carrega, resolve presets e valida um arquivo de cena.
    pub fn load(path: &Path) -> Result<Self, EngineError> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            EngineError::new(
                "E030",
                format!("n?o consegui ler a cena {}: {e}", path.display()),
                "verifique o caminho e as permiss?es do arquivo",
            )
        })?;
        Self::from_toml(&text, &path.display().to_string())
    }

    /// Parses, resolves presets and validates TOML text from a logical origin
    /// (packaged runtime reads the same scene text from the .pak).
    pub fn from_toml(text: &str, origin: &str) -> Result<Self, EngineError> {
        let mut scene: Scene = toml::from_str(text).map_err(|e| {
            EngineError::new(
                "E031",
                format!("cena {origin}: TOML inv?lido: {e}"),
                "confira o schema da cena (schema = 1, [[entities]])",
            )
        })?;
        if scene.schema != 1 {
            return Err(EngineError::new(
                "E032",
                format!("cena {origin}: schema {} n?o suportado", scene.schema),
                "use schema = 1",
            ));
        }
        scene
            .resolve_presets()
            .map_err(|e| e.at(origin.to_string(), 0))?;
        // Valida ANTES de qualquer muta??o: carga que falha n?o deixa a cena
        // parcialmente constru?da (ENG-01-09-S04).
        scene.validate().map_err(|e| {
            let mut e = e;
            e.file = origin.to_string();
            e
        })?;
        Ok(scene)
    }

    /// Aplica o preset como defaults; campos explícitos da entidade vencem.
    pub fn resolve_presets(&mut self) -> Result<(), EngineError> {
        for entity in &mut self.entities {
            let Some(name) = entity.preset.clone() else {
                continue;
            };
            let p = preset(&name).ok_or_else(|| {
                EngineError::new(
                    "E033",
                    format!(
                        "entidade {}: preset desconhecido: {name}",
                        entity.key
                    ),
                    "use player, enemy, wall, brick, bomb, explosion, powerup, exit, static, speaker, empty ou relay",
                )
            })?;
            crate::presets::merge_entity(entity, &p);
        }
        Ok(())
    }
}

/// Validação prévia: chaves únicas/não vazias, dependências, pais/sockets,
/// referências lógicas e mensagens declaradas (detalhes em scene_validate).
impl Scene {
    pub fn validate(&self) -> Result<(), EngineError> {
        validate::validate_scene(self)
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
#[path = "scene_validate.rs"]
mod validate;
