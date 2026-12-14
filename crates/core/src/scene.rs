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

#[derive(Debug, Default, Deserialize)]
pub struct SceneComponents {
    pub transform: Option<SceneTransform>,
    pub sprite: Option<SceneSprite>,
    pub velocity: Option<SceneVelocity>,
    pub collider: Option<SceneCollider>,
    #[serde(default)]
    pub props: BTreeMap<String, PropValue>,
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

#[derive(Debug, Deserialize)]
pub struct SceneController {
    pub module: String,
    #[serde(default)]
    pub events: Vec<String>,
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
                format!("não consegui ler a cena {}: {e}", path.display()),
                "verifique o caminho e as permissões do arquivo",
            )
        })?;
        let mut scene: Scene = toml::from_str(&text).map_err(|e| {
            EngineError::new(
                "E031",
                format!("cena {}: TOML inválido: {e}", path.display()),
                "confira o schema da cena (schema = 1, [[entities]])",
            )
        })?;
        if scene.schema != 1 {
            return Err(EngineError::new(
                "E032",
                format!(
                    "cena {}: schema {} não suportado",
                    path.display(),
                    scene.schema
                ),
                "use schema = 1",
            ));
        }
        scene
            .resolve_presets()
            .map_err(|e| e.at(path.display().to_string(), 0))?;
        // Valida ANTES de qualquer mutação: carga que falha não deixa a cena
        // parcialmente construída (ENG-01-09-S04).
        scene.validate().map_err(|e| {
            let mut e = e;
            e.file = path.display().to_string();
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

    /// Validação prévia: chaves únicas/não vazias, dependências e referências.
    pub fn validate(&self) -> Result<(), EngineError> {
        let mut seen: Vec<&str> = Vec::new();
        for entity in &self.entities {
            if entity.key.trim().is_empty() {
                return Err(EngineError::new(
                    "E014",
                    "entidade de cena sem key",
                    "toda entidade precisa de uma key única",
                ));
            }
            if seen.contains(&entity.key.as_str()) {
                return Err(EngineError::new(
                    "E014",
                    format!("chave duplicada na cena: {}", entity.key),
                    "keys de entidade são únicas na cena",
                ));
            }
            seen.push(&entity.key);
            if entity.components.sprite.is_some() && entity.components.transform.is_none() {
                return Err(EngineError::new(
                    "E013",
                    format!("entidade {}: Sprite exige Transform", entity.key),
                    "adicione [entities.components.transform] à entidade",
                ));
            }
            if entity.components.collider.is_some() && entity.components.transform.is_none() {
                return Err(EngineError::new(
                    "E013",
                    format!("entidade {}: Collider exige Transform", entity.key),
                    "adicione [entities.components.transform] à entidade",
                ));
            }
            if entity.components.velocity.is_some() && entity.components.transform.is_none() {
                return Err(EngineError::new(
                    "E013",
                    format!("entidade {}: Velocity exige Transform", entity.key),
                    "adicione [entities.components.transform] à entidade",
                ));
            }
            if let Some(controller) = &entity.controller
                && controller.module.trim().is_empty()
            {
                return Err(EngineError::new(
                    "E034",
                    format!("entidade {}: controller sem module", entity.key),
                    "use [entities.controller] module = \"nome\"",
                ));
            }
            if let Some(parent) = &entity.parent {
                if parent == &entity.key {
                    return Err(EngineError::new(
                        "E017",
                        format!("entidade {} não pode ser pai de si mesma", entity.key),
                        "escolha outro parent",
                    ));
                }
                if !seen.contains(&parent.as_str())
                    && !self.entities.iter().any(|e| &e.key == parent)
                {
                    return Err(EngineError::new(
                        "E018",
                        format!("entidade {}: parent inexistente: {parent}", entity.key),
                        "declare a entidade pai com a mesma key",
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
