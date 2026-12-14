//! Contratos da fila de gameplay (§3.2/§3.9): ordem, limites e payload.

use core::{GameBus, Payload};
use ecs::{EntityId, PropValue};

fn payload(key: &str) -> Payload {
    let mut p = Payload::new();
    p.insert(key.into(), PropValue::Int(1));
    p
}

#[test]
fn messages_keep_emission_order_and_target() {
    let mut bus = GameBus::new(8);
    let a = EntityId::new(1, 1);
    let b = EntityId::new(2, 1);
    bus.send(a, None, "first", payload("x")).unwrap();
    bus.send(b, Some(a), "second", payload("y")).unwrap();
    let messages = bus.take_messages();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].name, "first");
    assert_eq!(messages[1].target, b);
    assert_eq!(messages[1].origin, Some(a));
    assert!(bus.take_messages().is_empty(), "entrega única");
}

#[test]
fn overflow_is_structured_and_not_silent() {
    let mut bus = GameBus::new(1);
    let e = EntityId::new(0, 1);
    bus.send(e, None, "one", Payload::new()).unwrap();
    let err = bus.send(e, None, "two", Payload::new()).unwrap_err();
    assert_eq!(err.code, "E019");
    assert!(err.msg.contains("estourou"));
}

#[test]
fn invalid_payload_fails_before_queue() {
    let mut bus = GameBus::new(8);
    let e = EntityId::new(0, 1);
    assert_eq!(
        bus.send(e, None, "", Payload::new()).unwrap_err().code,
        "E019"
    );
    let mut big = Payload::new();
    for i in 0..17 {
        big.insert(format!("k{i}"), PropValue::Int(i));
    }
    assert_eq!(bus.send(e, None, "big", big).unwrap_err().code, "E019");
    assert!(bus.take_messages().is_empty(), "payload inválido não entra");
}

#[test]
fn events_are_separate_from_messages() {
    let mut bus = GameBus::new(8);
    let e = EntityId::new(0, 1);
    bus.emit(Some(e), "boom", payload("x")).unwrap();
    bus.send(e, None, "direct", Payload::new()).unwrap();
    assert_eq!(bus.take_events().len(), 1);
    assert_eq!(bus.take_messages().len(), 1);
}
