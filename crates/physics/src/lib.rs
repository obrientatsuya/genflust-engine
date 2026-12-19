//! Movimento e colisão mínimos em Rust (§2.5/§3.6), com spatial hash
//! incremental para consultas e raycast determinístico (ENG-06-04).
//!
//! `Physics` mantém os vetores de trabalho entre ticks; o `app` reutiliza uma
//! instância no system. Ordem determinística por slot.
use api::EngineError;
use core::{GameBus, Payload};
use ecs::{Collider, EntityId, PropValue, Transform, World};
use math::{Fixed, TICK_DT};

mod spatial;
pub use spatial::{RayHit, SpatialHash, query_overlaps, raycast, raycast_all};

/// Resultado de um passo de física.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StepStats {
    pub moved: usize,
    pub contacts: usize,
}

/// Buffers reutilizáveis do system (zero alocação após reserva).
#[derive(Default)]
pub struct Physics {
    entities: Vec<EntityId>,
    index: SpatialHash,
    candidates: Vec<EntityId>,
    broadphase: bool,
}

impl Physics {
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
            index: SpatialHash::new(),
            candidates: Vec::new(),
            broadphase: true,
        }
    }

    /// Measurement/disable switch: falls back to brute-force solid scanning.
    pub fn set_broadphase(&mut self, enabled: bool) {
        self.broadphase = enabled;
    }

    /// Capacidade dos buffers de trabalho (para teste/medição).
    pub fn workspace_capacity(&self) -> (usize, usize) {
        (self.entities.capacity(), self.candidates.capacity())
    }

    pub fn index_stats(&self) -> (usize, usize) {
        (self.index.len(), self.index.cells_len())
    }

    /// Integra velocidades e bloqueia contra sólidos (eixo X e depois Y).
    pub fn step(
        &mut self,
        world: &mut World,
        dt: Fixed,
        gravity: Fixed,
        bus: &mut GameBus,
    ) -> Result<StepStats, EngineError> {
        self.entities.clear();
        self.entities.extend(
            world
                .active()
                .into_iter()
                .filter(|e| world.velocity(*e).is_ok() && world.collider(*e).is_ok()),
        );
        self.index.sync(world);
        let mut stats = StepStats::default();
        for i in 0..self.entities.len() {
            let entity = self.entities[i];
            let mut velocity = world
                .velocity(entity)
                .map_err(|e| ecs::to_engine_error(e, entity))?;
            let Some(mut transform) = world.transform(entity).ok() else {
                continue;
            };
            if world.collider(entity).is_ok_and(|c| c.solid) {
                continue;
            }
            if gravity != Fixed::ZERO {
                velocity.y += gravity * dt;
                world
                    .set_velocity(entity, velocity.x, velocity.y)
                    .map_err(|e| ecs::to_engine_error(e, entity))?;
            }
            let dx = velocity.x * dt;
            let dy = velocity.y * dt;
            if dx == Fixed::ZERO && dy == Fixed::ZERO {
                continue;
            }
            let own = world.collider(entity).ok().unwrap_or(Collider {
                w: Fixed::ZERO,
                h: Fixed::ZERO,
                solid: false,
            });
            let before = transform;
            transform.x += dx;
            if self.blocked(world, transform, own) {
                transform.x = before.x;
            }
            transform.y += dy;
            if self.blocked(world, transform, own) {
                transform.y = before.y;
            }
            if transform != before {
                world
                    .set_transform(entity, transform)
                    .map_err(|e| ecs::to_engine_error(e, entity))?;
                stats.moved += 1;
            }
        }
        stats.contacts = publish_contacts(world, bus)?;
        Ok(stats)
    }

    fn blocked(&mut self, world: &World, at: Transform, own: Collider) -> bool {
        if own.w <= Fixed::ZERO || own.h <= Fixed::ZERO {
            return false;
        }
        if !self.broadphase {
            for other in world.active() {
                let (Ok(to), Ok(co)) = (world.transform(other), world.collider(other)) else {
                    continue;
                };
                if co.solid && overlaps(at, own, to, co) {
                    return true;
                }
            }
            return false;
        }
        self.candidates.clear();
        self.index
            .query(at.x, at.y, own.w, own.h, &mut self.candidates);
        for i in 0..self.candidates.len() {
            let other = self.candidates[i];
            let (Ok(to), Ok(co)) = (world.transform(other), world.collider(other)) else {
                continue;
            };
            if co.solid && overlaps(at, own, to, co) {
                return true;
            }
        }
        false
    }

    /// Um passo por tick fixo, sem gravidade global.
    pub fn step_default(
        &mut self,
        world: &mut World,
        bus: &mut GameBus,
    ) -> Result<StepStats, EngineError> {
        self.step(world, TICK_DT, Fixed::ZERO, bus)
    }
}

/// Conveniência para testes/fakes: uma instância descartável.
pub fn step(
    world: &mut World,
    dt: Fixed,
    gravity: Fixed,
    bus: &mut GameBus,
) -> Result<StepStats, EngineError> {
    Physics::new().step(world, dt, gravity, bus)
}

/// Conveniência para testes/fakes: um passo por tick com instância nova.
pub fn step_default(world: &mut World, bus: &mut GameBus) -> Result<StepStats, EngineError> {
    Physics::new().step_default(world, bus)
}

/// Publica um evento `contact` por par sobreposto com ao menos um sólido.
pub fn publish_contacts(world: &World, bus: &mut GameBus) -> Result<usize, EngineError> {
    let active = world.active();
    let mut count = 0;
    for (i, a) in active.iter().enumerate() {
        let (Ok(ta), Ok(ca)) = (world.transform(*a), world.collider(*a)) else {
            continue;
        };
        for b in &active[i + 1..] {
            let (Ok(tb), Ok(cb)) = (world.transform(*b), world.collider(*b)) else {
                continue;
            };
            if (ca.solid || cb.solid) && overlaps(ta, ca, tb, cb) {
                bus.emit(None, "contact", contact_payload(*a, *b))?;
                count += 1;
            }
        }
    }
    Ok(count)
}

fn overlaps(ta: Transform, a: Collider, tb: Transform, b: Collider) -> bool {
    ta.x < tb.x + b.w && ta.x + a.w > tb.x && ta.y < tb.y + b.h && ta.y + a.h > tb.y
}

/// `phys.overlap(a,b)`: consulta pura de AABB (sem efeito).
pub fn overlaps_entities(world: &World, a: EntityId, b: EntityId) -> bool {
    let (Ok(ta), Ok(ca)) = (world.transform(a), world.collider(a)) else {
        return false;
    };
    let (Ok(tb), Ok(cb)) = (world.transform(b), world.collider(b)) else {
        return false;
    };
    overlaps(ta, ca, tb, cb)
}

/// `phys.sweep(e,dx,dy)`: verdadeiro se o deslocamento AABB não colide.
pub fn can_sweep(world: &World, entity: EntityId, dx: Fixed, dy: Fixed) -> bool {
    let Ok(mut t) = world.transform(entity) else {
        return false;
    };
    let own = world.collider(entity).ok().unwrap_or(Collider {
        w: Fixed::ZERO,
        h: Fixed::ZERO,
        solid: false,
    });
    t.x += dx;
    t.y += dy;
    if own.w <= Fixed::ZERO || own.h <= Fixed::ZERO {
        return true;
    }
    let index = SpatialHash::from_world(world);
    let mut candidates = Vec::new();
    index.query(t.x, t.y, own.w, own.h, &mut candidates);
    for other in candidates {
        if other == entity {
            continue;
        }
        let (Ok(to), Ok(co)) = (world.transform(other), world.collider(other)) else {
            continue;
        };
        if co.solid && overlaps(t, own, to, co) {
            return false;
        }
    }
    true
}

/// Payload de contato com IDs crus (validáveis no tick seguinte).
pub fn contact_payload(a: EntityId, b: EntityId) -> Payload {
    let mut payload = Payload::new();
    payload.insert("a".into(), PropValue::Int(a.raw() as i64));
    payload.insert("b".into(), PropValue::Int(b.raw() as i64));
    payload
}

#[cfg(test)]
#[path = "physics_tests.rs"]
mod tests;
