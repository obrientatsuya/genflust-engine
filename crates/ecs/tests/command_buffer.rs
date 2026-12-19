//! Host validation contract for `ecs::CommandBuffer` (ENG-06-01-S03).
use api::Command;
use ecs::{CommandBuffer, EntityId, Lifecycle, World};
use math::Fixed;
#[test]
fn valid_batch_applies_and_retains_capacity() {
    let mut world = World::new();
    let id = world.spawn("p", Some(Fixed::from_int(1)), Some(Fixed::from_int(2)));
    world.set_velocity(id, Fixed::ZERO, Fixed::ZERO).unwrap();
    world.barrier();
    let mut buf = CommandBuffer::with_capacity(4);
    buf.push_set_pos(id, Fixed::from_int(10), Fixed::from_int(20));
    buf.push_set_vel(id, Fixed::from_int(3), Fixed::ZERO);
    assert_eq!(buf.apply(&mut world).unwrap(), 2);
    assert_eq!(
        world.pos(id).unwrap(),
        (Fixed::from_int(10), Fixed::from_int(20))
    );
    assert_eq!(world.velocity(id).unwrap().x, Fixed::from_int(3));
    buf.clear();
    buf.push_kill(id);
    assert_eq!(buf.apply(&mut world).unwrap(), 1);
    assert_eq!(world.lifecycle(id).unwrap(), Lifecycle::PendingRemoval);
}

#[test]
fn draw_and_mutation_share_atomic_batch() {
    let mut world = World::new();
    let id = world.spawn("p", Some(Fixed::from_int(1)), Some(Fixed::from_int(2)));
    world.barrier();
    let mut buf = CommandBuffer::new();
    buf.push_set_pos(id, Fixed::from_int(7), Fixed::from_int(8));
    buf.push_draw_rect(2, 3, 4, 5, 11);
    let mut commands = vec![Command::Clear { color: 0 }];
    assert_eq!(buf.apply_with(&mut world, &mut commands).unwrap(), 2);
    assert_eq!(world.pos(id).unwrap().0, Fixed::from_int(7));
    assert_eq!(commands.len(), 2);
    assert!(matches!(
        commands[1],
        Command::Rect {
            x: 2,
            y: 3,
            w: 4,
            h: 5,
            color: 11
        }
    ));
    // Malformed draw size rejects the whole batch, world and sink intact.
    let mut bad = CommandBuffer::new();
    bad.push_set_pos(id, Fixed::from_int(99), Fixed::from_int(99));
    bad.push_draw_rect(0, 0, 0, 4, 1);
    let mut sink = vec![Command::Clear { color: 0 }];
    assert_eq!(
        bad.apply_with(&mut world, &mut sink).unwrap_err().code,
        "E172"
    );
    assert_eq!(sink.len(), 1);
    assert_eq!(world.pos(id).unwrap().0, Fixed::from_int(7));
}

#[test]
fn malformed_or_stale_batches_are_atomic() {
    let mut world = World::new();
    let id = world.spawn("p", Some(Fixed::from_int(1)), Some(Fixed::from_int(2)));
    world.barrier();
    let mut good = CommandBuffer::new();
    good.push_set_pos(id, Fixed::from_int(9), Fixed::from_int(9));
    let mut bytes = good.bytes().to_vec();
    bytes[0] = 99;
    assert_eq!(
        CommandBuffer::from_bytes(bytes)
            .apply(&mut world)
            .unwrap_err()
            .code,
        "E172"
    );
    let mut truncated = good.bytes().to_vec();
    truncated.pop();
    assert_eq!(
        CommandBuffer::from_bytes(truncated)
            .apply(&mut world)
            .unwrap_err()
            .code,
        "E172"
    );
    let mut stale = CommandBuffer::new();
    stale.push_set_pos(EntityId::new(77, 3), Fixed::ZERO, Fixed::ZERO);
    assert_eq!(stale.apply(&mut world).unwrap_err().code, "E172");
    assert_eq!(world.pos(id).unwrap().0, Fixed::from_int(1));
}
