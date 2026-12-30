//! Serialização canônica e restauração do estado persistente (§3.9/ENG-04-05).
//!
//! Dados persistentes serializam em ordem canônica de key — independente da
//! ordem de criação/consulta. Filas em voo, tick, cena, RNG e sessão entram no
//! snapshot de projeto (`app`); aqui ficam mundo, componentes e relações.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Lifecycle;
use crate::extras::{Collider, ControllerConfig, PropValue, RemovePolicy};
use crate::world::World;
use math::Fixed;

/// Estado persistente de uma entidade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub key: String,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub transform: Option<[Fixed; 2]>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub sprite: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub velocity: Option<[Fixed; 2]>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub collider: Option<Collider>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub controller: Option<ControllerConfig>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub audio_source: Option<crate::AudioSource>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty", default)]
    pub props: BTreeMap<String, PropValue>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub relation_offset: Option<[Fixed; 2]>,
    #[serde(default)]
    pub remove_policy: RemovePolicy,
}

/// Snapshot completo: versão + entidades + estado de sessão explícito.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub entities: Vec<EntitySnapshot>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty", default)]
    pub session: BTreeMap<String, PropValue>,
}

const fn default_version() -> u32 {
    1
}

impl Snapshot {
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_else(|_| String::new())
    }

    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// Reconstrói o mundo em um `World` novo; valida versão, keys e relações.
    pub fn restore(&self) -> Result<World, String> {
        if self.version != 1 {
            return Err(format!("snapshot schema {} não suportado", self.version));
        }
        let mut world = World::new();
        for entity in &self.entities {
            let id = world.spawn_with_tags(entity.tags.clone(), None, None);
            if let Some(t) = entity.transform {
                world
                    .add_transform(id, crate::Transform { x: t[0], y: t[1] })
                    .map_err(|e| format!("{e:?}"))?;
            }
            if let Some(asset) = &entity.sprite {
                world
                    .add_sprite(
                        id,
                        crate::Sprite {
                            asset: asset.clone(),
                        },
                    )
                    .map_err(|e| format!("{e:?}"))?;
            }
            if let Some(c) = entity.collider {
                world.add_collider(id, c).map_err(|e| format!("{e:?}"))?;
            }
            if let Some(v) = entity.velocity {
                world
                    .set_velocity(id, v[0], v[1])
                    .map_err(|e| format!("{e:?}"))?;
            }
            if let Some(controller) = &entity.controller {
                world.set_controller(id, controller.clone());
            }
            if let Some(source) = &entity.audio_source {
                world
                    .set_audio_source(id, source.clone())
                    .map_err(|e| format!("{e:?}"))?;
            }
            for (key, value) in &entity.props {
                world.set_prop(id, key, value.clone());
            }
            world.set_remove_policy(id, entity.remove_policy);
            if !entity.key.is_empty() {
                world
                    .set_name(id, &entity.key)
                    .map_err(|e| format!("{e:?}"))?;
            }
        }
        world.barrier();
        for entity in &self.entities {
            let (parent_key, offset) = match (entity.parent.as_deref(), entity.relation_offset) {
                (None, None) => continue,
                (Some(key), Some(offset)) => (key, offset),
                _ => {
                    return Err(format!(
                        "relação incompleta em '{}': parent e relation_offset vêm juntos",
                        entity.key
                    ));
                }
            };
            // Relação é serializada por key: entidade sem key não sobrevive ao
            // snapshot, então o restore falha explícito (nunca perde calado).
            if entity.key.is_empty() || parent_key.is_empty() {
                return Err(format!(
                    "relação sem key (filho '{}', pai '{parent_key}'): dê set_name antes do snapshot",
                    entity.key
                ));
            }
            let child = world
                .resolve(&entity.key)
                .ok_or_else(|| format!("entidade {} ausente", entity.key))?;
            let parent = world
                .resolve(parent_key)
                .ok_or_else(|| format!("pai ausente: {parent_key}"))?;
            world
                .attach_with_offset(child, parent, offset[0], offset[1])
                .map_err(|e| format!("{e:?}"))?;
        }
        world.session = self.session.clone();
        Ok(world)
    }
}

impl World {
    /// Snapshot canônico por key; empates sem key preservam ordem de slot.
    pub fn snapshot(&self) -> Snapshot {
        let mut entities = Vec::new();
        for (i, slot) in self.slots.iter().enumerate() {
            if slot.lifecycle != Lifecycle::Active {
                continue;
            }
            let idx = i as u32;
            entities.push(EntitySnapshot {
                key: slot.name.clone().unwrap_or_default(),
                tags: slot.tags.clone(),
                transform: self.transforms.get(idx).map(|t| [t.x, t.y]),
                sprite: self.sprites.get(idx).map(|s| s.asset.clone()),
                velocity: self.velocities.get(idx).map(|v| [v.x, v.y]),
                collider: self.colliders.get(idx).copied(),
                controller: slot.controller.clone(),
                audio_source: slot.audio_source.clone(),
                props: slot.props.0.clone(),
                // Pai sem key vira Some("") (par com relation_offset): o
                // restore detecta e devolve erro explícito em vez de sumir.
                parent: slot.attach.map(|a| {
                    self.slots
                        .get(a.parent.index() as usize)
                        .and_then(|s| s.name.clone())
                        .unwrap_or_default()
                }),
                relation_offset: slot.attach.map(|a| [a.offset_x, a.offset_y]),
                remove_policy: slot.remove_policy,
            });
        }
        entities.sort_by(|a, b| a.key.cmp(&b.key));
        Snapshot {
            version: 1,
            entities,
            session: self.session.clone(),
        }
    }
}
