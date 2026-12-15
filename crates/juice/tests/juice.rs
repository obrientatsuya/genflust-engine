use api::Command;
use ecs::{PropValue, World};
use juice::Juice;

fn base() -> Vec<Command> {
    vec![Command::Rect {
        x: 1,
        y: 1,
        w: 2,
        h: 2,
        color: 7,
    }]
}

#[test]
fn shake_particles_and_tween_are_deterministic_and_visual_only() {
    let mut juice = Juice::new();
    juice.shake(3.0, 0.2);
    juice.burst(10.0, 10.0, "spark", 4);
    juice.fx("explosion", 2.0, 3.0).unwrap();
    let mut frame0 = base();
    juice.decorate(&mut frame0, 0);
    let mut same = base();
    juice.decorate(&mut same, 0);
    assert!(frame0.len() > 1);
    assert_eq!(frame0, same, "mesmo frame = mesma saída");
    let mut frame2 = base();
    juice.decorate(&mut frame2, 2);
    assert_ne!(frame0, frame2, "frame diferente muda shake");
    let mut world = World::new();
    juice.step(0.016, &mut world);
    assert!(!juice.particles.is_empty());
    assert!(juice.hitstop_active());
    assert_eq!(juice.fx("nope", 0.0, 0.0).unwrap_err().code, "E147");
}

#[test]
fn tween_updates_prop_and_expires() {
    let mut juice = Juice::new();
    let mut world = World::new();
    let e = world.spawn("p", None, None);
    world.set_prop(e, "hp", PropValue::Int(0));
    juice.tween(e.raw(), "hp", 10.0, 0.1, "linear").unwrap();
    juice.step(0.05, &mut world);
    let value = world
        .props(e)
        .unwrap()
        .get("hp")
        .and_then(PropValue::as_f64)
        .unwrap();
    assert!(value > 0.0 && value < 10.0, "tween parcial: {value}");
    juice.step(0.06, &mut world);
    assert_eq!(
        world
            .props(e)
            .unwrap()
            .get("hp")
            .and_then(PropValue::as_f64),
        Some(10.0)
    );
    assert!(juice.tweens.is_empty());
}
