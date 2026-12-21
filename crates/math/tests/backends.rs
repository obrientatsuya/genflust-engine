//! Backends de matemática determinística: Q16.16 default e Q32.32 opt-in.

use math::{BACKEND_ID, FRAC_BITS, Fixed, TICK_DT};

#[test]
fn backend_constants_and_rounding_are_consistent() {
    if cfg!(feature = "q32") {
        assert_eq!(BACKEND_ID, "q32_32");
        assert_eq!(FRAC_BITS, 32);
        assert_eq!(i128::from(Fixed::ONE.to_bits()), 1i128 << 32);
        assert_eq!(i128::from(Fixed::from_int(2).to_bits()), 2i128 << 32);
        assert!((TICK_DT.to_f64() - 1.0 / 60.0).abs() < 1e-7);
    } else {
        assert_eq!(BACKEND_ID, "q16_16");
        assert_eq!(FRAC_BITS, 16);
        assert_eq!(Fixed::ONE.to_bits(), 65_536);
        assert!((TICK_DT.to_f64() - 1.0 / 60.0).abs() < 1e-3);
    }
    assert_eq!(Fixed::from_int(3) * Fixed::from_int(2), Fixed::from_int(6));
    assert_eq!(Fixed::from_int(4).sqrt(), Fixed::from_int(2));
    assert_eq!(Fixed::from_int(-1).checked_sqrt(), None);
    assert_eq!(Fixed::MAX + Fixed::ONE, Fixed::MAX);
    assert_eq!(Fixed::from_f32(f32::NAN), Err(math::FixedError::Nan));
    let half = Fixed::from_f64(0.5).unwrap();
    assert_eq!(half + half, Fixed::ONE);
    let (sin, cos) = Fixed::from_int(1).sin_cos();
    let err = (sin.to_f64() - 1.0f64.sin()).abs() + (cos.to_f64() - 1.0f64.cos()).abs();
    assert!(err < 1e-3, "CORDIC errado: {err}");
    // Addition/multiplication/divisão determinísticos e arredondamento.
    let third = Fixed::from_int(1) / Fixed::from_int(3);
    assert!((third.to_f64() - 1.0 / 3.0).abs() < 0.001);
    let raw = Fixed::from_f64(1.25).unwrap().to_bits();
    assert_eq!(Fixed::from_bits(raw).to_f64(), 1.25);
}
