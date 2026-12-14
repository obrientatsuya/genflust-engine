//! Reset/realocação de slots: troca de cena invalida handles antigos mesmo
//! quando o índice é reutilizado (§3.7/ENG-03-05).

use crate::EntityId;
use crate::Lifecycle;
use crate::Transform;
use crate::soa::SoA;
use crate::world::{Op, Slot, World};

impl World {
    /// Esvazia o mundo para troca de cena: invalida TODOS os handles antigos
    /// (geração incrementada), limpa relações/filas e reinicia as colunas.
    pub fn clear(&mut self) {
        self.pending.clear();
        self.free.clear();
        for (index, slot) in self.slots.iter_mut().enumerate() {
            let generation = slot.generation.wrapping_add(1).max(1);
            *slot = Slot {
                generation,
                ..Slot::vacant()
            };
            self.free.push(index as u32);
        }
        self.names.clear();
        self.tags.clear();
        self.transforms = SoA::new();
        self.sprites = SoA::new();
        self.velocities = SoA::new();
        self.colliders = SoA::new();
        self.transforms.grow(self.slots.len());
        self.sprites.grow(self.slots.len());
        self.velocities.grow(self.slots.len());
        self.colliders.grow(self.slots.len());
    }

    /// Reserva um ID pendente durante o tick; ativa na barreira.
    pub fn spawn(
        &mut self,
        tag: impl Into<String>,
        x: Option<math::Fixed>,
        y: Option<math::Fixed>,
    ) -> EntityId {
        let tag = tag.into();
        let tags = if tag.is_empty() {
            Vec::new()
        } else {
            vec![tag]
        };
        self.spawn_with_tags(tags, x, y)
    }

    /// Reserva uma entidade com a lista completa de tags (cena/preset).
    pub fn spawn_with_tags(
        &mut self,
        tags: Vec<String>,
        x: Option<math::Fixed>,
        y: Option<math::Fixed>,
    ) -> EntityId {
        let id = self.alloc();
        let index = id.index();
        let slot = &mut self.slots[index as usize];
        slot.lifecycle = Lifecycle::Pending;
        slot.tags = tags;
        if x.is_some() || y.is_some() {
            self.transforms.insert(
                index,
                Transform {
                    x: x.unwrap_or(math::Fixed::ZERO),
                    y: y.unwrap_or(math::Fixed::ZERO),
                },
            );
        }
        self.pending.push_back(Op::Spawn {
            tag: self.slots[index as usize]
                .tags
                .first()
                .cloned()
                .unwrap_or_default(),
            x,
            y,
        });
        id
    }

    pub(crate) fn alloc(&mut self) -> EntityId {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            slot.generation = slot.generation.wrapping_add(1);
            EntityId::new(index, slot.generation)
        } else {
            let index = self.slots.len() as u32;
            self.slots.push(Slot {
                generation: 1,
                ..Slot::vacant()
            });
            let slots = self.slots.len();
            self.transforms.grow(slots);
            self.sprites.grow(slots);
            self.velocities.grow(slots);
            self.colliders.grow(slots);
            EntityId::new(index, 1)
        }
    }
}
