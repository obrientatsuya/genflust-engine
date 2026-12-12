//! O renderer de referência cumpre a mesma suíte de contrato que o fake (#21).

use gfx::{Palette, SoftwareRenderer};

#[test]
fn software_renderer_satisfies_contract_suite() {
    contract_suite::renderer_contract(|| SoftwareRenderer::new(Palette::default()));
}
