//! Reexport do crate `math` para manter `core::Fixed` como contrato público.
pub use math::{BACKEND_ID, FRAC_BITS, Fixed, FixedError, TICK_DT};

/// Converte segundos (borda de tempo) para Q16.16.
pub fn seconds(value: f64) -> Result<Fixed, FixedError> {
    Fixed::from_f64(value)
}
