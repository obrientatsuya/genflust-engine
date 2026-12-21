use super::InputState;
use api::InputSource;

#[test]
fn transitions_live_for_one_frame() {
    let mut input = InputState::new();
    input.begin_frame();
    input.queue("right", true);
    input.begin_frame();
    assert!(input.down("right"));
    assert!(input.pressed("right"));
    assert!(!input.released("right"));

    input.begin_frame();
    assert!(input.down("right"));
    assert!(!input.pressed("right"), "pressed não repete");

    input.queue("right", false);
    input.begin_frame();
    assert!(!input.down("right"));
    assert!(input.released("right"));
    assert!(!input.pressed("right"));

    input.begin_frame();
    assert!(!input.released("right"), "released não repete");
}

#[test]
fn tap_inside_one_frame_keeps_both_transitions() {
    let mut input = InputState::new();
    input.begin_frame();
    input.queue("jump", true);
    input.queue("jump", false);
    input.begin_frame();
    assert!(!input.down("jump"));
    assert!(input.pressed("jump"), "tap não pode ser perdido");
    assert!(input.released("jump"));
}

#[test]
fn opposite_keys_cancel_the_axis() {
    let mut input = InputState::new();
    input.begin_frame();
    input.queue("left", true);
    input.queue("right", true);
    input.begin_frame();
    assert_eq!(input.axis("left", "right"), 0.0);
}

#[test]
fn recording_annotates_the_next_frame() {
    let mut input = InputState::new();
    input.start_recording();
    input.queue("right", true);
    input.begin_frame();
    input.queue("right", false);
    input.begin_frame();

    let events = input.drain_recorded();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].frame, 0);
    assert!(events[0].down);
    assert_eq!(events[1].frame, 1);
    assert!(!events[1].down);
    assert_eq!(input.frame(), 2);
    assert!(input.drain_recorded().is_empty(), "drain não duplica");

    input.stop_recording();
    input.queue("left", true);
    assert!(input.drain_recorded().is_empty(), "captura desligada");
}

#[test]
fn release_all_queues_recorded_ups() {
    let mut input = InputState::new();
    input.start_recording();
    input.queue("a", true);
    input.queue("b", true);
    input.begin_frame();
    input.release_all();
    assert!(input.down("a"), "só aplica na fronteira");
    input.begin_frame();
    assert!(!input.down("a"));
    assert!(input.released("a"));
    let events = input.drain_recorded();
    assert_eq!(events.len(), 4);
    assert_eq!((events[2].frame, events[2].down), (1, false));
    assert_eq!((events[3].frame, events[3].down), (1, false));
}

#[test]
fn actions_resolve_to_any_bound_key() {
    use std::collections::BTreeMap;

    let mut bindings = BTreeMap::new();
    bindings.insert(
        "jump".to_string(),
        vec!["space".to_string(), "z".to_string()],
    );
    bindings.insert("left".to_string(), vec!["a".to_string()]);
    bindings.insert("right".to_string(), vec!["d".to_string()]);

    let mut input = InputState::with_bindings(bindings);
    input.begin_frame();
    input.queue("space", true);
    input.queue("a", true);
    input.begin_frame();

    assert!(input.down("jump"), "ação resolve qualquer tecla");
    assert!(input.pressed("jump"));
    assert!(input.down("left"));
    assert!(!input.down("right"));
    assert_eq!(input.axis("left", "right"), -1.0);

    input.queue("space", false);
    input.begin_frame();
    assert!(!input.down("jump"));
    assert!(input.released("jump"));
    assert!(input.down("left"), "outra tecla da ação continua válida");
}

#[test]
fn players_are_isolated_and_snapshot_roundtrips() {
    let mut input = InputState::new();
    input.start_recording();
    input.begin_frame();
    input.queue_for(1, "left", true);
    input.queue_for(2, "bomb", true);
    input.begin_frame();
    assert!(!input.down_for(0, "left"));
    assert!(input.down_for(1, "left"));
    assert!(input.pressed_for(1, "left"));
    assert!(input.down_for(2, "bomb"));
    let snap = input.full_snapshot();
    let events = input.drain_recorded_players();
    assert_eq!(events.len(), 2);

    input.queue_for(1, "left", false);
    input.begin_frame();
    assert!(!input.down_for(1, "left"));
    assert!(input.down_for(2, "bomb"));
    input.restore_full(&snap);
    assert!(input.down_for(1, "left"));
    assert!(input.pressed_for(1, "left"));
    assert!(!input.down_for(1, "right"));
}
