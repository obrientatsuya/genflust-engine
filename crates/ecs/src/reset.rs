//! Reset/realocação de slots: troca de cena invalida handles antigos mesmo
//! quando o índice é reutilizado (§3.7/ENG-03-05).

use crate::EntityId;
use crate::soa::SoA;
use crate::world::{Slot, World};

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
