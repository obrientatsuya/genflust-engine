//! Montagem de cena em World (separada para manter R1):
//! aplica componentes/relações válidos antes do primeiro tick.

use std::path::Path;

use api::EngineError;
use ecs::{Collider, ControllerConfig, Sprite, Transform, World};

use crate::scene::SceneEntity;

use crate::Scene;

impl Scene {
    /// Monta a cena no mundo ANTES do primeiro tick (§3.2).
    pub fn mount(&self, world: &mut World, source: &Path) -> Result<(), EngineError> {
        let file = source.display().to_string();
        let fail = |e: ecs::ComponentError, id: ecs::EntityId| {
            ecs::to_engine_error(e, id).at(file.clone(), 0)
        };
        for entity in &self.entities {
            let id = world.spawn_with_tags(entity.tags.clone(), None, None);
            if let Some(t) = &entity.components.transform {
                world
                    .add_transform(id, Transform { x: t.x, y: t.y })
                    .map_err(|e| fail(e, id))?;
            }
            if let Some(s) = &entity.components.sprite {
                world
                    .add_sprite(
                        id,
                        Sprite {
                            asset: s.asset.clone(),
                        },
                    )
                    .map_err(|e| fail(e, id))?;
            }
            if let Some(v) = &entity.components.velocity {
                world
                    .set_velocity(id, v.vx, v.vy)
                    .map_err(|e| fail(e, id))?;
            }
            if let Some(c) = &entity.components.collider {
                world
                    .add_collider(
                        id,
                        Collider {
                            w: c.w,
                            h: c.h,
                            solid: c.solid,
                        },
                    )
                    .map_err(|e| fail(e, id))?;
            }
            if let Some(source) = &entity.components.audio_source {
                world
                    .set_audio_source(
                        id,
                        ecs::AudioSource {
                            sound: source.sound.clone(),
                            volume: source.volume,
                            channel: source.channel.clone(),
                        },
                    )
                    .map_err(|e| fail(e, id))?;
            }
            for (key, value) in controller_state(entity) {
                world.set_prop(id, key, value.clone());
            }
            for (key, value) in &entity.components.props {
                world.set_prop(id, key, value.clone());
            }
            for (name, offset) in &entity.sockets {
                world.add_socket(id, name, offset[0], offset[1]);
            }
            if let Some(controller) = &entity.controller {
                world.set_controller(
                    id,
                    ControllerConfig {
                        module: controller.module.clone(),
                        events: controller.events.clone(),
                    },
                );
            }
            if let Some(policy) = entity.remove_policy {
                world.set_remove_policy(id, policy);
            }
            world.set_name(id, &entity.key).map_err(|e| fail(e, id))?;
        }
        world.barrier();
        for entity in &self.entities {
            let Some(parent_key) = &entity.parent else {
                continue;
            };
            let child = world.resolve(&entity.key).ok_or_else(|| {
                EngineError::new(
                    "E010",
                    format!("entidade ausente: {}", entity.key),
                    "confira a key",
                )
            })?;
            let parent = world.resolve(parent_key).ok_or_else(|| {
                EngineError::new(
                    "E018",
                    format!("entidade pai ausente: {parent_key}"),
                    "declare o parent na cena",
                )
            })?;
            world
                .attach(child, parent, entity.socket.as_deref(), entity.attach_align)
                .map_err(|e| fail(e, child))?;
        }
        Ok(())
    }
}
fn controller_state(entity: &SceneEntity) -> impl Iterator<Item = (&String, &ecs::PropValue)> {
    entity
        .controller
        .iter()
        .flat_map(|controller| controller.state.iter())
}
