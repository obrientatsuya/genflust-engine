//! #17: o núcleo roda o tick com passos falsos, sem importar backend ou
//! ferramenta. O `app` injeta os passos reais (Luau/render) na composição.

use std::cell::RefCell;
use std::rc::Rc;

use core::Tick;

#[test]
fn tick_runs_fake_steps_in_contract_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut tick = Tick::new();

    let update_log = log.clone();
    tick.set_update(Box::new(move || {
        update_log.borrow_mut().push("update");
        Ok(())
    }));
    let draw_log = log.clone();
    tick.set_draw(Box::new(move || {
        draw_log.borrow_mut().push("draw");
        Ok(())
    }));

    let mut trace = Vec::new();
    tick.frame(&mut trace).expect("fake steps");

    assert_eq!(*log.borrow(), ["update", "draw"]);
    assert_eq!(trace, ["update", "draw"]);
}

#[test]
fn tick_stops_at_first_fake_failure() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut tick = Tick::new();

    let update_log = log.clone();
    tick.set_update(Box::new(move || {
        update_log.borrow_mut().push("update");
        Err(api::EngineError::new("E999", "falha falsa", "nenhuma"))
    }));
    let draw_log = log.clone();
    tick.set_draw(Box::new(move || {
        draw_log.borrow_mut().push("draw");
        Ok(())
    }));

    let mut trace = Vec::new();
    let err = tick.frame(&mut trace).expect_err("erro propaga");
    assert_eq!(err.code, "E999");
    assert_eq!(*log.borrow(), ["update"], "draw não roda após falha");
    assert_eq!(trace, ["update"]);
}
