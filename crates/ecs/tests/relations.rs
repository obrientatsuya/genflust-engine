//! Contratos de relação espacial (§3.10): socket, ciclo, posição e remoção.

use ecs::{Collider, RemovePolicy, Transform, World};

fn pair() -> (World, ecs::EntityId, ecs::EntityId) {
    let mut w = World::new();
    let parent = w.spawn("parent", Some(100.0), Some(50.0));
    w.set_name(parent, "parent").unwrap();
    w.add_socket(parent, "hand", 4.0, -2.0);
    let child = w.spawn("child", Some(10.0), Some(10.0));
    w.set_name(child, "child").unwrap();
    w.barrier();
    (w, parent, child)
}

#[test]
fn attach_preserves_world_and_follows_parent() {
    let (mut w, parent, child) = pair();
    w.attach(child, parent, None, false).unwrap();
    assert_eq!(w.transform(child).unwrap(), Transform { x: 10.0, y: 10.0 });
    w.set_transform(parent, Transform { x: 200.0, y: 100.0 })
        .unwrap();
    w.apply_hierarchy();
    assert_eq!(w.transform(child).unwrap(), Transform { x: 110.0, y: 60.0 });
    w.detach(child).unwrap();
    w.set_transform(parent, Transform { x: 0.0, y: 0.0 })
        .unwrap();
    w.apply_hierarchy();
    assert_eq!(w.transform(child).unwrap(), Transform { x: 110.0, y: 60.0 });
}

#[test]
fn align_uses_named_socket_and_unknown_socket_fails() {
    let (mut w, parent, child) = pair();
    assert!(w.attach(child, parent, Some("nope"), true).is_err());
    w.attach(child, parent, Some("hand"), true).unwrap();
    w.apply_hierarchy();
    assert_eq!(w.transform(child).unwrap(), Transform { x: 104.0, y: 48.0 });
}

#[test]
fn cycle_is_rejected_before_mutation() {
    let (mut w, parent, child) = pair();
    w.attach(child, parent, None, false).unwrap();
    let err = w.attach(parent, child, None, false).unwrap_err();
    assert!(matches!(err, ecs::ComponentError::Cycle));
    assert_eq!(
        w.transform(parent).unwrap(),
        Transform { x: 100.0, y: 50.0 }
    );
}

#[test]
fn remove_policy_detach_keeps_child_and_destroy_removes_it() {
    let (mut w, parent, child) = pair();
    w.attach(child, parent, None, false).unwrap();
    w.kill(parent).unwrap();
    w.barrier();
    assert!(w.lifecycle(child).is_ok());

    let (mut w, parent, child) = pair();
    w.set_remove_policy(parent, RemovePolicy::Destroy);
    w.attach(child, parent, None, false).unwrap();
    w.kill(parent).unwrap();
    w.barrier();
    assert!(
        w.lifecycle(child).is_err(),
        "filho destruído na mesma barreira"
    );
}

#[test]
fn clear_invalidates_old_handles_even_if_slot_is_reused() {
    let mut w = World::new();
    let old = w.spawn("a", Some(1.0), Some(1.0));
    w.set_name(old, "a").unwrap();
    w.barrier();
    w.clear();
    let new = w.spawn("b", Some(2.0), Some(2.0));
    assert_ne!(old, new);
    assert!(
        w.transform(old).is_err(),
        "handle da cena anterior é rejeitado"
    );
}

#[test]
fn collider_depends_on_transform() {
    let mut w = World::new();
    let e = w.spawn("x", None, None);
    assert!(
        w.add_collider(
            e,
            Collider {
                w: 1.0,
                h: 1.0,
                solid: false
            }
        )
        .is_err()
    );
}
