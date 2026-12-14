use super::*;
use ecs::{Collider, Transform, World};

fn body(w: &mut World, tag: &str, x: f32, y: f32, solid: bool) -> EntityId {
    let e = w.spawn(tag, Some(x), Some(y));
    w.add_collider(
        e,
        Collider {
            w: 10.0,
            h: 10.0,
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
    assert!(can_sweep(&w, player, 5.0, 0.0));
    assert!(!can_sweep(&w, player, 15.0, 0.0));
    let _ = wall;
}

#[test]
fn gravity_accelerates_velocity() {
    let mut w = World::new();
    let e = body(&mut w, "faller", 0.0, 0.0, false);
    w.set_velocity(e, 0.0, 0.0).unwrap();
    w.barrier();
    let mut bus = GameBus::default();
    let mut physics = Physics::new();
    physics.step(&mut w, 0.5, 20.0, &mut bus).unwrap();
    assert!(w.velocity(e).unwrap().y > 0.0);
    assert!(w.transform(e).unwrap().y > 0.0);
}

#[test]
fn step_integrates_velocity_and_reports_contact() {
    let mut w = World::new();
    body(&mut w, "wall", 20.0, 0.0, true);
    let player = body(&mut w, "player", 0.0, 0.0, false);
    w.set_velocity(player, 60.0, 0.0).unwrap();
    w.barrier();
    let mut bus = GameBus::default();
    let stats = step(&mut w, 1.0 / 60.0, 0.0, &mut bus).unwrap();
    assert_eq!(stats.moved, 1);
    assert_eq!(w.transform(player).unwrap(), Transform { x: 1.0, y: 0.0 });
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
    let stats = physics.step(&mut w, 1.0 / 60.0, 0.0, &mut bus).unwrap();
    assert_eq!(stats.contacts, 1);
    let events = bus.take_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].name, "contact");
    let a = events[0].payload.get("a").unwrap();
    assert!(a.as_f64().is_some());
}

#[test]
fn storage_permutation_does_not_change_result() {
    fn run(wall_first: bool) -> (f32, f32) {
        let mut w = World::new();
        if wall_first {
            body(&mut w, "wall", 8.0, 0.0, true);
            let p = body(&mut w, "player", 0.0, 0.0, false);
            w.set_velocity(p, 60.0, 0.0).unwrap();
        } else {
            let p = body(&mut w, "player", 0.0, 0.0, false);
            w.set_velocity(p, 60.0, 0.0).unwrap();
            body(&mut w, "wall", 8.0, 0.0, true);
        }
        w.barrier();
        let mut bus = GameBus::default();
        let mut physics = Physics::new();
        physics.step(&mut w, 1.0 / 60.0, 0.0, &mut bus).unwrap();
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
    w.set_velocity(player, 1.0, 0.0).unwrap();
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
