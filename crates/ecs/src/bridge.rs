//! Ponte por buffers (ENGINE_VISION2 §3.6-A/ADR 0006, fase 6): estado SoA
//! contíguo para leitura em lote pelo Luau/tooling. A API pública continua
//! `ent.pos`; o buffer é invisível ao agente e reutilizado entre frames.

use crate::World;

pub const RECORD_BYTES: usize = 16;

/// Buffer contíguo `raw:u32, x:f32, y:f32` (little-endian) por Transform ativo.
#[derive(Debug, Default)]
pub struct PositionBuffer {
    bytes: Vec<u8>,
    epoch: u64,
    len: u32,
    capacity: usize,
}

impl PositionBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sincroniza o mundo no buffer reutilizando a alocação (sem alocar por
    /// frame quando a capacidade já cobre as entidades ativas).
    pub fn sync(&mut self, world: &World) {
        let active: Vec<_> = world
            .active()
            .into_iter()
            .filter(|e| world.transform(*e).is_ok())
            .collect();
        let needed = active.len() * RECORD_BYTES;
        if needed > self.capacity {
            self.bytes.resize(needed, 0);
            self.capacity = needed;
        } else {
            self.bytes.resize(needed, 0);
        }
        for (index, entity) in active.iter().enumerate() {
            let Ok(transform) = world.transform(*entity) else {
                continue;
            };
            let offset = index * RECORD_BYTES;
            self.bytes[offset..offset + 8].copy_from_slice(&entity.raw().to_le_bytes());
            self.bytes[offset + 8..offset + 12]
                .copy_from_slice(&transform.x.to_f32().to_le_bytes());
            self.bytes[offset + 12..offset + 16]
                .copy_from_slice(&transform.y.to_f32().to_le_bytes());
        }
        self.len = active.len() as u32;
        self.epoch += 1;
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn position(&self, raw: u64) -> Option<(f32, f32)> {
        for chunk in self.bytes.as_chunks::<RECORD_BYTES>().0 {
            let id = u64::from_le_bytes(chunk[0..8].try_into().ok()?);
            if id == raw {
                let x = f32::from_le_bytes(chunk[8..12].try_into().ok()?);
                let y = f32::from_le_bytes(chunk[12..16].try_into().ok()?);
                return Some((x, y));
            }
        }
        None
    }

    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn len(&self) -> u32 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_reuses_capacity_and_mirrors_world() {
        let mut world = World::new();
        let a = world.spawn(
            "a",
            Some(math::Fixed::from_int(3)),
            Some(math::Fixed::from_int(4)),
        );
        let b = world.spawn(
            "b",
            Some(math::Fixed::from_int(5)),
            Some(math::Fixed::from_int(6)),
        );
        world.barrier();
        let mut buffer = PositionBuffer::new();
        buffer.sync(&world);
        assert_eq!(buffer.len(), 2);
        assert_eq!(buffer.position(a.raw()), Some((3.0, 4.0)));
        assert_eq!(buffer.position(b.raw()), Some((5.0, 6.0)));
        let capacity = buffer.capacity;
        world
            .set_transform(
                b,
                crate::Transform {
                    x: math::Fixed::from_int(9),
                    y: math::Fixed::from_int(10),
                },
            )
            .unwrap();
        buffer.sync(&world);
        assert_eq!(buffer.position(b.raw()), Some((9.0, 10.0)));
        assert_eq!(buffer.capacity, capacity, "capacidade reutilizada");
        assert!(buffer.epoch() >= 2);
    }
}
