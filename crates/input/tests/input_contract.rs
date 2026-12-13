//! O estado real de input cumpre a mesma suíte de contrato que o fake (#21).

use api::InputSource;
use input::InputState;

#[test]
fn input_state_satisfies_contract_suite() {
    let mut state = InputState::new();
    state.begin_frame();
    state.queue("left", true);
    state.begin_frame();
    assert!(state.down("left"));

    state.queue("left", false);
    state.queue("jump", true);
    state.queue("right", true);
    state.begin_frame();

    contract_suite::input_contract(&state, "right", "jump", "left");
}
