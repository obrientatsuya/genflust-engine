//! O registro real cumpre a mesma suíte de contrato que o fake (#21).

use assets::Registry;

#[test]
fn registry_satisfies_contract_suite() {
    contract_suite::asset_loader_contract(Registry::new);
}
