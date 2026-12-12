//! Contrato do `Fixed` Q16.16 (#50): faixa, precisão, overflow determinístico,
//! trigonometria e golden hash cross-OS.

use std::f32::consts::PI;

use core::Fixed;
use core::math::FixedError;

fn f(value: f32) -> Fixed {
    Fixed::from_f32(value).expect("valor na faixa")
}

fn close(actual: Fixed, expected: f32, tolerance: f32) {
    let got = actual.to_f32();
    assert!(
        (got - expected).abs() <= tolerance,
        "esperado {expected}, obtido {got} (raw {})",
        actual.to_bits()
    );
}

#[test]
fn conversions_use_q16_16_and_floor_integers() {
    assert_eq!(Fixed::from_int(1).to_bits(), 65_536);
    assert_eq!(Fixed::from_bits(65_536).to_f32(), 1.0);
    assert_eq!(Fixed::from_f32(0.5).unwrap().to_bits(), 32_768);
    assert_eq!(Fixed::from_bits(-32_768).to_int(), -1);
    assert_eq!(Fixed::from_bits(98_304).to_int(), 1);
    assert_eq!(Fixed::from_int(40_000), Fixed::MAX);
    assert_eq!(Fixed::from_int(-40_000), Fixed::MIN);
    assert_eq!(Fixed::from_f32(f32::NAN), Err(FixedError::Nan));
    assert_eq!(Fixed::from_f32(40_000.0), Err(FixedError::OutOfRange));
    assert_eq!(Fixed::from_f32(-40_000.0), Err(FixedError::OutOfRange));
}

#[test]
fn arithmetic_rounds_and_saturates() {
    assert_eq!(Fixed::from_int(3) * Fixed::from_int(2), Fixed::from_int(6));
    assert_eq!(
        Fixed::from_int(1) / Fixed::from_int(3),
        Fixed::from_bits(21_845)
    );
    assert_eq!(Fixed::from_bits(1) * Fixed::from_bits(1), Fixed::ZERO);

    assert_eq!(Fixed::MAX + Fixed::ONE, Fixed::MAX);
    assert_eq!(Fixed::MIN - Fixed::ONE, Fixed::MIN);
    assert_eq!(Fixed::MAX * Fixed::from_int(2), Fixed::MAX);
    assert_eq!(Fixed::from_int(1) / Fixed::ZERO, Fixed::MAX);
    assert_eq!(Fixed::from_int(-1) / Fixed::ZERO, Fixed::MIN);
    assert_eq!(Fixed::ZERO / Fixed::ZERO, Fixed::ZERO);

    assert_eq!(Fixed::MAX.checked_add(Fixed::ONE), None);
    assert_eq!(Fixed::ONE.checked_div(Fixed::ZERO), None);
    assert_eq!(Fixed::from_int(-1).abs(), Fixed::ONE);
    assert_eq!(Fixed::from_int(-1).signum(), -Fixed::ONE);
}

#[test]
fn sqrt_is_deterministic_and_negative_is_explicit() {
    assert_eq!(Fixed::from_int(4).sqrt(), Fixed::from_int(2));
    close(Fixed::from_int(2).sqrt(), std::f32::consts::SQRT_2, 0.001);
    assert_eq!(Fixed::from_int(-1).sqrt(), Fixed::ZERO);
    assert_eq!(Fixed::from_int(-1).checked_sqrt(), None);
}

#[test]
fn trig_matches_known_values() {
    close(Fixed::ZERO.sin(), 0.0, 0.001);
    close(Fixed::ZERO.cos(), 1.0, 0.001);
    close(f(PI / 2.0).sin(), 1.0, 0.001);
    close(f(PI / 2.0).cos(), 0.0, 0.001);
    close(f(PI).sin(), 0.0, 0.001);
    close(f(PI).cos(), -1.0, 0.001);
    close(f(PI / 6.0).sin(), 0.5, 0.002);
    close(f(PI / 6.0).cos(), 0.866_025, 0.002);
    close(f(-PI / 4.0).sin(), -std::f32::consts::FRAC_1_SQRT_2, 0.002);
    close(f(2.0 * PI + 0.5).sin(), 0.479_425, 0.002);
}

#[test]
fn golden_hash_is_stable_across_os() {
    let mut acc = Fixed::from_int(1);
    for i in 0..256 {
        let angle = Fixed::from_bits(i * 257 - 10_000);
        let (sin, cos) = angle.sin_cos();
        acc = acc * cos + sin / Fixed::from_int(3);
        if i % 7 == 0 {
            acc = acc.sqrt();
        }
        acc += Fixed::from_bits(i * 37);
    }

    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in acc.to_bits().to_le_bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    assert_eq!(
        hash, 12_958_802_609_168_350_290,
        "hash golden do Fixed mudou (#50)"
    );
}

#[test]
#[ignore = "medição manual (#50); rode com --ignored --nocapture"]
fn bench_fixed_ops() {
    use std::hint::black_box;
    use std::time::Instant;

    const N: u32 = 1_000_000;
    let a = Fixed::from_bits(12_345);
    let b = Fixed::from_bits(67_890);

    let start = Instant::now();
    let mut acc = Fixed::ZERO;
    for _ in 0..N {
        acc = black_box(acc + black_box(a) * black_box(b));
    }
    let mul = start.elapsed();

    let start = Instant::now();
    for _ in 0..N {
        acc = black_box(black_box(acc).sqrt());
    }
    let sqrt = start.elapsed();

    let start = Instant::now();
    for i in 0..N {
        acc = black_box(black_box(Fixed::from_bits(i as i32)).sin());
    }
    let sin = start.elapsed();

    println!(
        "fixed bench: mul {:.2} ns/op, sqrt {:.2} ns/op, sin {:.2} ns/op (acc raw {})",
        mul.as_nanos() as f64 / f64::from(N),
        sqrt.as_nanos() as f64 / f64::from(N),
        sin.as_nanos() as f64 / f64::from(N),
        acc.to_bits()
    );
}
