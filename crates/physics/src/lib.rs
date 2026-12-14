//! Movimento e colisão mínimos em Rust (§2.5/§3.6): integra `Velocity` em
//! batch, resolve AABB contra corpos estáticos e publica contatos.
//! Ordem determinística por slot; nenhuma alocação por entidade no passo
//! além dos vetores de trabalho reutilizados pelo chamador.

use api::{EngineError, TICK_DT};
use core::{GameBus, Payload};
use ecs::{Collider, EntityId, PropValue, Transform, World};

/// Resultado de um passo de física.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StepStats {
    pub moved: usize,
    pub contacts: usize,
}

/// Integra velocidades e bloqueia contra sólidos (eixo X e depois Y, para
/// permitir deslizar sem atravessar parede). `gravity` é aceleração em px/s².
pub fn step(
    world: &mut World,
    dt: f32,
    gravity: f32,
    bus: &mut GameBus,
) -> Result<StepStats, EngineError> {
    let entities: Vec<EntityId> = world
        .active()
        .into_iter()
        .filter(|e| world.velocity(*e).is_ok() && world.collider(*e).is_ok())
        .collect();
    let solids: Vec<(Transform, Collider)> = world
        .active()
        .into_iter()
        .filter_map(|e| {
            let collider = world.collider(e).ok()?;
            if !collider.solid {
                return None;
            }
            Some((world.transform(e).ok()?, collider))
        })
        .collect();
    let mut stats = StepStats::default();
    for entity in entities {
        let mut velocity = world
            .velocity(entity)
            .map_err(|e| ecs::to_engine_error(e, entity))?;
        let Some(mut transform) = world.transform(entity).ok() else {
            continue;
        };
        if world.collider(entity).is_ok_and(|c| c.solid) {
            continue;
        }
        if gravity != 0.0 {
            velocity.y += gravity * dt;
            world
                .set_velocity(entity, velocity.x, velocity.y)
                .map_err(|e| ecs::to_engine_error(e, entity))?;
        }
        let dx = velocity.x * dt;
        let dy = velocity.y * dt;
        if dx == 0.0 && dy == 0.0 {
            continue;
        }
        let own = world.collider(entity).ok().unwrap_or(Collider {
            w: 0.0,
            h: 0.0,
            solid: false,
        });
        let before = transform;
        transform.x += dx;
        if solids.iter().any(|(t, c)| overlaps(transform, own, *t, *c)) {
            transform.x = before.x;
        }
        transform.y += dy;
        if solids.iter().any(|(t, c)| overlaps(transform, own, *t, *c)) {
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

/// Publica um evento `contact` por par sobreposto com ao menos um sólido.
/// IDs são revalidados na entrega do próximo tick (§3.9).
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
pub fn can_sweep(world: &World, entity: EntityId, dx: f32, dy: f32) -> bool {
    let Ok(mut t) = world.transform(entity) else {
        return false;
    };
    let own = world.collider(entity).ok().unwrap_or(Collider {
        w: 0.0,
        h: 0.0,
        solid: false,
    });
    t.x += dx;
    t.y += dy;
    for other in world.active() {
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

/// Default do jogo: um passo por tick fixo, sem gravidade global.
pub fn step_default(world: &mut World, bus: &mut GameBus) -> Result<StepStats, EngineError> {
    step(world, TICK_DT as f32, 0.0, bus)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ecs::{Collider, Transform, World};

    #[test]
    fn sweep_blocks_wall() {
        let mut w = World::new();
        let wall = w.spawn("wall", Some(20.0), Some(0.0));
        w.add_collider(
            wall,
            Collider {
                w: 10.0,
                h: 10.0,
                solid: true,
            },
        )
        .unwrap();
        let player = w.spawn("player", Some(0.0), Some(0.0));
        w.add_collider(
            player,
            Collider {
                w: 10.0,
                h: 10.0,
                solid: false,
            },
        )
        .unwrap();
        w.barrier();
        assert!(can_sweep(&w, player, 5.0, 0.0));
        assert!(!can_sweep(&w, player, 15.0, 0.0));
    }

    #[test]
    fn gravity_accelerates_velocity() {
        let mut w = World::new();
        let e = w.spawn("faller", Some(0.0), Some(0.0));
        w.add_collider(
            e,
            Collider {
                w: 10.0,
                h: 10.0,
                solid: false,
            },
        )
        .unwrap();
        w.set_velocity(e, 0.0, 0.0).unwrap();
        w.barrier();
        let mut bus = GameBus::default();
        step(&mut w, 0.5, 20.0, &mut bus).unwrap();
        assert!(w.velocity(e).unwrap().y > 0.0);
        assert!(w.transform(e).unwrap().y > 0.0);
    }

    #[test]
    fn step_integrates_velocity_and_reports_contact() {
        let mut w = World::new();
        let wall = w.spawn("wall", Some(20.0), Some(0.0));
        w.add_collider(
            wall,
            Collider {
                w: 10.0,
                h: 10.0,
                solid: true,
            },
        )
        .unwrap();
        let player = w.spawn("player", Some(0.0), Some(0.0));
        w.add_collider(
            player,
            Collider {
                w: 10.0,
                h: 10.0,
                solid: false,
            },
        )
        .unwrap();
        w.set_velocity(player, 60.0, 0.0).unwrap();
        w.barrier();
        let mut bus = GameBus::default();
        let stats = step(&mut w, 1.0 / 60.0, 0.0, &mut bus).unwrap();
        assert_eq!(stats.moved, 1);
        assert_eq!(w.transform(player).unwrap(), Transform { x: 1.0, y: 0.0 });
        // Ainda longe; sem contato.
        assert_eq!(stats.contacts, 0);
    }
}
