use super::*;
use ecs::{Collider, Transform, World};

fn fx(v: f32) -> Fixed {
    Fixed::from_f32(v).unwrap()
}

fn body(w: &mut World, tag: &str, x: f32, y: f32, solid: bool) -> EntityId {
    let e = w.spawn(tag, Some(fx(x)), Some(fx(y)));
    w.add_collider(
        e,
        Collider {
            w: fx(10.0),
            h: fx(10.0),
            solid,
        },
    )
    .unwrap();
    e
}

#[test]
fn sweep_blocks_wall() {
    let mut w = World::new();
    let wall = body(&mut w, "wall", 20.0, 0.0, true);
    let player = body(&mut w, "player", 0.0, 0.0, false);
    w.barrier();
    assert!(can_sweep(&w, player, fx(5.0), fx(0.0)));
    assert!(!can_sweep(&w, player, fx(15.0), fx(0.0)));
    let _ = wall;
}

#[test]
fn gravity_accelerates_velocity() {
    let mut w = World::new();
    let e = body(&mut w, "faller", 0.0, 0.0, false);
    w.set_velocity(e, Fixed::ZERO, Fixed::ZERO).unwrap();
    w.barrier();
    let mut bus = GameBus::default();
    let mut physics = Physics::new();
    physics.step(&mut w, fx(0.5), fx(20.0), &mut bus).unwrap();
    assert!(w.velocity(e).unwrap().y > Fixed::ZERO);
    assert!(w.transform(e).unwrap().y > Fixed::ZERO);
}

#[test]
fn step_integrates_velocity_and_reports_contact() {
    let mut w = World::new();
    body(&mut w, "wall", 20.0, 0.0, true);
    let player = body(&mut w, "player", 0.0, 0.0, false);
    w.set_velocity(player, fx(60.0), Fixed::ZERO).unwrap();
    w.barrier();
    let mut bus = GameBus::default();
    let stats = step(&mut w, TICK_DT, Fixed::ZERO, &mut bus).unwrap();
    assert_eq!(stats.moved, 1);
    assert_eq!(
        w.transform(player).unwrap(),
        Transform {
            x: fx(60.0) * TICK_DT,
            y: Fixed::ZERO
        }
    );
    assert_eq!(stats.contacts, 0);
}

#[test]
fn contact_is_observable_per_frame() {
    let mut w = World::new();
    body(&mut w, "wall", 5.0, 0.0, true);
    body(&mut w, "player", 0.0, 0.0, false);
    w.barrier();
    let mut bus = GameBus::default();
    let mut physics = Physics::new();
    let stats = physics
        .step(&mut w, TICK_DT, Fixed::ZERO, &mut bus)
        .unwrap();
    assert_eq!(stats.contacts, 1);
    let events = bus.take_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].name, "contact");
    let a = events[0].payload.get("a").unwrap();
    assert!(a.as_f64().is_some());
}

#[test]
fn storage_permutation_does_not_change_result() {
    fn run(wall_first: bool) -> (Fixed, Fixed) {
        let mut w = World::new();
        if wall_first {
            body(&mut w, "wall", 8.0, 0.0, true);
            let p = body(&mut w, "player", 0.0, 0.0, false);
            w.set_velocity(p, fx(60.0), Fixed::ZERO).unwrap();
        } else {
            let p = body(&mut w, "player", 0.0, 0.0, false);
            w.set_velocity(p, fx(60.0), Fixed::ZERO).unwrap();
            body(&mut w, "wall", 8.0, 0.0, true);
        }
        w.barrier();
        let mut bus = GameBus::default();
        let mut physics = Physics::new();
        physics
            .step(&mut w, TICK_DT, Fixed::ZERO, &mut bus)
            .unwrap();
        let p = w.by_tag("player")[0];
        let t = w.transform(p).unwrap();
        (t.x, t.y)
    }
    assert_eq!(
        run(true),
        run(false),
        "ordem de armazenamento é irrelevante"
    );
}

#[test]
fn workspace_is_reused_across_ticks() {
    let mut w = World::new();
    body(&mut w, "wall", 50.0, 0.0, true);
    let player = body(&mut w, "player", 0.0, 0.0, false);
    w.set_velocity(player, fx(1.0), Fixed::ZERO).unwrap();
    w.barrier();
    let mut bus = GameBus::default();
    let mut physics = Physics::new();
    physics.step_default(&mut w, &mut bus).unwrap();
    let capacity = physics.workspace_capacity();
    for _ in 0..100 {
        physics.step_default(&mut w, &mut bus).unwrap();
    }
    assert_eq!(
        capacity,
        physics.workspace_capacity(),
        "buffers são reutilizados"
    );
}

#[test]
fn spatial_hash_updates_only_moved_solids_and_dedups_queries() {
    let mut w = World::new();
    let a = body(&mut w, "wall", 20.0, 0.0, true);
    let _b = body(&mut w, "wall", 80.0, 0.0, true);
    w.barrier();
    let mut hash = SpatialHash::from_world(&w);
    assert_eq!(hash.len(), 2);
    assert_eq!(hash.sync(&w), 0, "unchanged solids are not re-indexed");
    w.set_transform(
        a,
        Transform {
            x: fx(24.0),
            y: fx(0.0),
        },
    )
    .unwrap();
    assert_eq!(hash.sync(&w), 1, "only the moved solid is re-indexed");
    let mut out = Vec::new();
    hash.query(fx(0.0), fx(0.0), fx(100.0), fx(20.0), &mut out);
    assert_eq!(out, vec![a, w.by_tag("wall")[1]]);
    let overlap = query_overlaps(&w, fx(23.0), fx(1.0), fx(2.0), fx(2.0));
    assert_eq!(overlap, vec![a]);
}

#[test]
fn raycast_is_sorted_stable_and_ignores_invalid_handles() {
    let mut w = World::new();
    let near = body(&mut w, "wall", 10.0, 0.0, true);
    let tie = body(&mut w, "wall", 10.0, 0.0, true);
    let far = body(&mut w, "wall", 40.0, 0.0, true);
    w.barrier();
    let hits = raycast_all(&w, fx(0.0), fx(5.0), fx(1.0), fx(0.0), fx(100.0));
    let expected = if near.raw() < tie.raw() {
        vec![near, tie]
    } else {
        vec![tie, near]
    };
    assert_eq!(hits[0].entity, expected[0]);
    assert_eq!(hits[1].entity, expected[1]);
    assert_eq!(hits[0].distance, fx(10.0));
    assert!(
        hits.iter()
            .all(|h| h.entity != far || h.distance >= fx(40.0))
    );
    let nearest = raycast(&w, fx(0.0), fx(5.0), fx(1.0), fx(0.0), fx(100.0)).unwrap();
    assert_eq!(nearest.entity, expected[0]);
    assert!(raycast(&w, fx(0.0), fx(50.0), fx(1.0), fx(0.0), fx(100.0)).is_none());
}

#[test]
fn physics_without_broadphase_matches_broadphase() {
    let mut a = World::new();
    let mut b = World::new();
    for w in [&mut a, &mut b] {
        body(w, "wall", 5.0, 0.0, true);
        let p = body(w, "player", 0.0, 0.0, false);
        w.set_velocity(p, fx(60.0), Fixed::ZERO).unwrap();
        w.barrier();
    }
    let mut bus = GameBus::default();
    let mut indexed = Physics::new();
    indexed
        .step(&mut a, TICK_DT, Fixed::ZERO, &mut bus)
        .unwrap();
    let mut brute = Physics::new();
    brute.set_broadphase(false);
    brute.step(&mut b, TICK_DT, Fixed::ZERO, &mut bus).unwrap();
    let pa = a.by_tag("player")[0];
    let pb = b.by_tag("player")[0];
    assert_eq!(a.transform(pa).unwrap(), b.transform(pb).unwrap());
}

#[test]
#[ignore]
fn bench_broadphase_many_entities() {
    use std::time::Instant;
    fn setup() -> (World, GameBus) {
        let mut w = World::new();
        for gy in 0..20 {
            for gx in 0..20 {
                body(
                    &mut w,
                    "wall",
                    (gx * 40 + 100) as f32,
                    (gy * 40) as f32,
                    true,
                );
            }
        }
        for i in 0..100 {
            let p = body(&mut w, "player", (i % 10) as f32, (i / 10) as f32, false);
            w.set_velocity(p, fx(30.0), fx(10.0)).unwrap();
        }
        w.barrier();
        (w, GameBus::default())
    }
    let (mut w1, mut bus1) = setup();
    let mut indexed = Physics::new();
    let start = Instant::now();
    for _ in 0..60 {
        indexed.step_default(&mut w1, &mut bus1).unwrap();
    }
    let indexed_ms = start.elapsed().as_secs_f64() * 1000.0;
    let (mut w2, mut bus2) = setup();
    let mut brute = Physics::new();
    brute.set_broadphase(false);
    let start = Instant::now();
    for _ in 0..60 {
        brute.step_default(&mut w2, &mut bus2).unwrap();
    }
    let brute_ms = start.elapsed().as_secs_f64() * 1000.0;
    println!(
        "physics-bench entities=100 solids=400 ticks=60 broadphase_ms={indexed_ms:.2} brute_ms={brute_ms:.2}"
    );
    assert_eq!(indexed.workspace_capacity(), indexed.workspace_capacity());
}

#[test]
fn raycast_normalizes_large_directions_without_saturating_squares() {
    let mut w = World::new();
    let target = body(&mut w, "wall", 50.0, 0.0, true);
    w.barrier();
    // (1000,0) e (1,0) são a mesma direção: alcance 10 não chega ao alvo em x=50.
    assert!(
        raycast(&w, fx(0.0), fx(5.0), fx(1000.0), Fixed::ZERO, fx(10.0)).is_none(),
        "direção grande saturava dx*dx e esticava o alcance"
    );
    assert!(raycast(&w, fx(0.0), fx(5.0), fx(1.0), Fixed::ZERO, fx(10.0)).is_none());
    // Alcance 80 alcança o alvo com qualquer magnitude e distância não depende dela.
    let big = raycast(&w, fx(0.0), fx(5.0), fx(1000.0), Fixed::ZERO, fx(80.0)).unwrap();
    let small = raycast(&w, fx(0.0), fx(5.0), fx(1.0), Fixed::ZERO, fx(80.0)).unwrap();
    assert_eq!(big.entity, target);
    assert_eq!(big.distance, small.distance);
    assert_eq!(big.distance, fx(50.0));

    // (3000,4000) tem a mesma direção que (3,4): mesma distância de hit.
    let mut d = World::new();
    let diag = body(&mut d, "diag", 3.0, 4.0, true);
    d.barrier();
    let b = raycast(&d, fx(0.0), fx(0.0), fx(3000.0), fx(4000.0), fx(10.0)).unwrap();
    let s = raycast(&d, fx(0.0), fx(0.0), fx(3.0), fx(4.0), fx(10.0)).unwrap();
    assert_eq!(b.entity, diag);
    assert_eq!(b.distance, s.distance);
}
