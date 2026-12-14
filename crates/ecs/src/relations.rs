//! Relações espaciais (§3.10): um pai, socket opcional, ciclo rejeitado,
//! posição mundial preservada por padrão e filhos resolvidos pai→filho.

use crate::extras::{Attach, ControllerConfig, Props, RemovePolicy};
use crate::world::{ComponentError, World};
use crate::{EntityId, Lifecycle};

impl World {
    /// Registra um socket nomeado (offset local relativo ao pai).
    pub fn add_socket(&mut self, entity: EntityId, name: &str, x: math::Fixed, y: math::Fixed) {
        if let Ok(slot) = self.slot_mut(entity) {
            slot.sockets.insert(name.to_string(), (x, y));
        }
    }

    pub fn socket(&self, entity: EntityId, name: &str) -> Option<(math::Fixed, math::Fixed)> {
        self.slot(entity)
            .ok()
            .and_then(|slot| slot.sockets.get(name).copied())
    }

    /// `ent.attach(child, parent, socket, align)`: valida tudo antes de mudar.
    pub fn attach(
        &mut self,
        child: EntityId,
        parent: EntityId,
        socket: Option<&str>,
        align: bool,
    ) -> Result<(), ComponentError> {
        if child == parent {
            return Err(ComponentError::Cycle);
        }
        self.active_slot(child)?;
        self.active_slot(parent)?;
        if self.transforms.get(child.index()).is_none()
            || self.transforms.get(parent.index()).is_none()
        {
            return Err(ComponentError::Missing("Transform"));
        }
        // Ciclo: subir a cadeia do pai; se alcançar o filho, rejeita.
        let mut cursor = Some(parent);
        let mut guard = 0;
        while let Some(id) = cursor {
            if id == child {
                return Err(ComponentError::Cycle);
            }
            cursor = self
                .slot(id)
                .ok()
                .and_then(|slot| slot.attach.map(|a| a.parent));
            guard += 1;
            if guard > self.slots.len() as u32 {
                return Err(ComponentError::Cycle);
            }
        }
        let socket_offset = match socket {
            Some(name) => self
                .socket(parent, name)
                .ok_or_else(|| ComponentError::Socket(name.to_string()))?,
            None => (math::Fixed::ZERO, math::Fixed::ZERO),
        };
        let p = self
            .transforms
            .get(parent.index())
            .copied()
            .unwrap_or_default();
        let c = self
            .transforms
            .get(child.index())
            .copied()
            .unwrap_or_default();
        let (offset_x, offset_y) = if align {
            socket_offset
        } else {
            // Preserva o mundo no momento do attach e passa a acompanhar o pai.
            (c.x - p.x, c.y - p.y)
        };
        self.slot_mut(child)?.attach = Some(Attach {
            parent,
            offset_x,
            offset_y,
        });
        Ok(())
    }

    /// Restaura uma relação já resolvida (snapshot): offset local preservado.
    pub fn attach_with_offset(
        &mut self,
        child: EntityId,
        parent: EntityId,
        offset_x: math::Fixed,
        offset_y: math::Fixed,
    ) -> Result<(), ComponentError> {
        if child == parent {
            return Err(ComponentError::Cycle);
        }
        self.active_slot(child)?;
        self.active_slot(parent)?;
        if self.transforms.get(child.index()).is_none()
            || self.transforms.get(parent.index()).is_none()
        {
            return Err(ComponentError::Missing("Transform"));
        }
        let mut cursor = Some(parent);
        let mut guard = 0;
        while let Some(id) = cursor {
            if id == child {
                return Err(ComponentError::Cycle);
            }
            cursor = self
                .slot(id)
                .ok()
                .and_then(|slot| slot.attach.map(|a| a.parent));
            guard += 1;
            if guard > self.slots.len() as u32 {
                return Err(ComponentError::Cycle);
            }
        }
        self.slot_mut(child)?.attach = Some(Attach {
            parent,
            offset_x,
            offset_y,
        });
        Ok(())
    }

    /// `ent.detach(child)`: volta a ser raiz mantendo a posição atual.
    pub fn detach(&mut self, child: EntityId) -> Result<(), ComponentError> {
        self.active_slot(child)?;
        self.slot_mut(child)?.attach = None;
        Ok(())
    }

    pub fn parent_of(&self, entity: EntityId) -> Option<EntityId> {
        self.slot(entity)
            .ok()
            .and_then(|slot| slot.attach.map(|a| a.parent))
    }

    /// Filhos ativos em ordem estável de slot.
    pub fn children(&self, parent: EntityId) -> Vec<EntityId> {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.lifecycle == Lifecycle::Active)
            .filter(|(_, s)| s.attach.is_some_and(|a| a.parent == parent))
            .map(|(i, s)| EntityId::new(i as u32, s.generation))
            .collect()
    }

    pub fn set_remove_policy(&mut self, entity: EntityId, policy: RemovePolicy) {
        if let Ok(slot) = self.slot_mut(entity) {
            slot.remove_policy = policy;
        }
    }

    /// Resolve a hierarquia uma vez por tick: pai antes de filho, ordem estável.
    pub fn apply_hierarchy(&mut self) {
        let mut order: Vec<(u32, u32)> = self
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.lifecycle == Lifecycle::Active && s.attach.is_some())
            .map(|(i, _)| (self.depth(i as u32), i as u32))
            .collect();
        order.sort_unstable();
        for (_, index) in order {
            let Some(attach) = self.slots[index as usize].attach else {
                continue;
            };
            let Some(parent) = self.transforms.get(attach.parent.index()).copied() else {
                continue;
            };
            self.transforms.insert(
                index,
                crate::Transform {
                    x: parent.x + attach.offset_x,
                    y: parent.y + attach.offset_y,
                },
            );
        }
    }

    fn depth(&self, index: u32) -> u32 {
        let mut depth = 0;
        let mut cursor = self.slots[index as usize].attach;
        while let Some(attach) = cursor {
            depth += 1;
            cursor = self
                .slots
                .get(attach.parent.index() as usize)
                .and_then(|s| s.attach);
            if depth > self.slots.len() as u32 {
                break;
            }
        }
        depth
    }

    pub fn set_controller(&mut self, entity: EntityId, config: ControllerConfig) {
        if let Ok(slot) = self.slot_mut(entity) {
            slot.controller = Some(config);
        }
    }

    pub fn controller(&self, entity: EntityId) -> Option<&ControllerConfig> {
        self.slot(entity)
            .ok()
            .and_then(|slot| slot.controller.as_ref())
    }

    pub fn controllers(&self) -> Vec<(EntityId, ControllerConfig)> {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.lifecycle == Lifecycle::Active)
            .filter_map(|(i, s)| {
                s.controller
                    .clone()
                    .map(|c| (EntityId::new(i as u32, s.generation), c))
            })
            .collect()
    }

    pub fn props(&self, entity: EntityId) -> Result<&Props, ComponentError> {
        Ok(&self.slot(entity)?.props)
    }

    pub fn set_prop(&mut self, entity: EntityId, key: &str, value: crate::PropValue) {
        if let Ok(slot) = self.slot_mut(entity) {
            slot.props.set(key, value);
        }
    }

    fn active_slot(&self, entity: EntityId) -> Result<(), ComponentError> {
        if matches!(self.slot(entity)?.lifecycle, Lifecycle::Removed) {
            return Err(ComponentError::Stale);
        }
        Ok(())
    }
}
