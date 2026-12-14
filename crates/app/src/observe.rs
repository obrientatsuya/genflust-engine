//! Instrumentação de observação do `Project` (ENG-02-03): eventos de
//! spawn/remoção e hash por tick. Só chamado com assinantes; a simulação nunca
//! lê o barramento (R9).

use std::collections::BTreeSet;

use api::{EngineError, EventSink, Value};
use ecs::World;
use events::EventBus;

pub(crate) fn entities(
    bus: &mut EventBus,
    world: &World,
    last: &mut BTreeSet<u64>,
    tick: u64,
) -> Result<(), EngineError> {
    let active: BTreeSet<u64> = world
        .active()
        .into_iter()
        .map(|entity| entity.raw())
        .collect();
    let spawned: Vec<u64> = active.difference(last).copied().collect();
    let removed: Vec<u64> = last.difference(&active).copied().collect();
    bus.set_tick(tick);
    for id in spawned {
        bus.emit(
            "entity_spawned",
            Value::map(vec![("id".into(), Value::i(id as i64))]),
        )?;
    }
    for id in removed {
        bus.emit(
            "entity_removed",
            Value::map(vec![("id".into(), Value::i(id as i64))]),
        )?;
    }
    *last = active;
    Ok(())
}

pub(crate) fn state_changed(bus: &mut EventBus, tick: u64, hash: u64) -> Result<(), EngineError> {
    if !bus.has_subscribers() {
        return Ok(());
    }
    bus.set_tick(tick);
    bus.emit(
        "state_changed",
        Value::map(vec![
            ("tick".into(), Value::i(tick as i64)),
            ("hash".into(), Value::s(format!("{hash:016x}"))),
        ]),
    )
}
