//! Acessos de componentes com validação de dependência (ENGINE_VISION2 §3.7).

use crate::EntityId;
use crate::components::{Sprite, Transform, Velocity};
use crate::extras::Collider;
use crate::world::{ComponentError, World};

impl World {
    pub fn add_transform(&mut self, entity: EntityId, t: Transform) -> Result<(), ComponentError> {
        self.slot_mut(entity)?;
        self.transforms.insert(entity.index(), t);
        Ok(())
    }

    pub fn transform(&self, entity: EntityId) -> Result<Transform, ComponentError> {
        self.slot(entity)?;
        self.transforms
            .get(entity.index())
            .copied()
            .ok_or(ComponentError::Missing("Transform"))
    }

    pub fn set_transform(&mut self, entity: EntityId, t: Transform) -> Result<(), ComponentError> {
        self.slot_mut(entity)?;
        if self.transforms.get(entity.index()).is_none() {
            return Err(ComponentError::Missing("Transform"));
        }
        self.transforms.insert(entity.index(), t);
        Ok(())
    }

    /// Leitura simples da posição (ENG-01-12-S02): nunca revela o armazenamento.
    pub fn pos(&self, entity: EntityId) -> Result<(math::Fixed, math::Fixed), ComponentError> {
        let t = self.transform(entity)?;
        Ok((t.x, t.y))
    }

    /// `Sprite` exige `Transform` (§3.7: dependência explícita).
    pub fn add_sprite(&mut self, entity: EntityId, sprite: Sprite) -> Result<(), ComponentError> {
        self.slot_mut(entity)?;
        if self.transforms.get(entity.index()).is_none() {
            return Err(ComponentError::Dependency {
                component: "Sprite",
                required: "Transform",
            });
        }
        self.sprites.insert(entity.index(), sprite);
        Ok(())
    }

    pub fn sprite(&self, entity: EntityId) -> Result<&Sprite, ComponentError> {
        self.slot(entity)?;
        self.sprites
            .get(entity.index())
            .ok_or(ComponentError::Missing("Sprite"))
    }

    /// `Velocity` exige `Transform` (intenção de movimento sobre uma posição).
    pub fn set_velocity(
        &mut self,
        entity: EntityId,
        vx: math::Fixed,
        vy: math::Fixed,
    ) -> Result<(), ComponentError> {
        self.slot_mut(entity)?;
        if self.transforms.get(entity.index()).is_none() {
            return Err(ComponentError::Dependency {
                component: "Velocity",
                required: "Transform",
            });
        }
        self.velocities
            .insert(entity.index(), Velocity { x: vx, y: vy });
        Ok(())
    }

    pub fn velocity(&self, entity: EntityId) -> Result<Velocity, ComponentError> {
        self.slot(entity)?;
        self.velocities
            .get(entity.index())
            .copied()
            .ok_or(ComponentError::Missing("Velocity"))
    }

    /// `Collider` exige `Transform` (AABB posicionado no mundo).
    pub fn add_collider(
        &mut self,
        entity: EntityId,
        collider: Collider,
    ) -> Result<(), ComponentError> {
        self.slot_mut(entity)?;
        if self.transforms.get(entity.index()).is_none() {
            return Err(ComponentError::Dependency {
                component: "Collider",
                required: "Transform",
            });
        }
        self.colliders.insert(entity.index(), collider);
        Ok(())
    }

    pub fn collider(&self, entity: EntityId) -> Result<Collider, ComponentError> {
        self.slot(entity)?;
        self.colliders
            .get(entity.index())
            .copied()
            .ok_or(ComponentError::Missing("Collider"))
    }

    pub fn set_audio_source(
        &mut self,
        entity: EntityId,
        source: crate::AudioSource,
    ) -> Result<(), ComponentError> {
        self.slot_mut(entity)?.audio_source = Some(source);
        Ok(())
    }

    pub fn audio_source(&self, entity: EntityId) -> Result<&crate::AudioSource, ComponentError> {
        self.slot(entity)?
            .audio_source
            .as_ref()
            .ok_or(ComponentError::Missing("AudioSource"))
    }

    /// Contagens de presença por componente (contiguidade observável).
    pub fn component_counts(&self) -> (usize, usize, usize) {
        (
            self.transforms.len(),
            self.sprites.len(),
            self.velocities.len(),
        )
    }
}
