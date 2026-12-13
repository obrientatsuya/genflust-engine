//! Matemática determinística Q16.16 (ADR 0005, #50).
//!
//! `Fixed` = i32 com 16 bits inteiros e 16 fracionários: faixa ±32768,
//! resolução 2^-16. Operadores saturam no limite; `checked_*` devolve `None`
//! quando o chamador precisa distinguir overflow. Aritmética usa i64 como
//! intermediário; nada de f32/f64 no hot path.

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

/// Bits fracionários do Q16.16.
pub const FRAC_BITS: u32 = 16;

/// Número de ponto fixo Q16.16 (i32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Fixed(i32);

/// Falha de conversão na borda (NaN ou fora da faixa).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedError {
    Nan,
    OutOfRange,
}

impl Fixed {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1 << FRAC_BITS);
    pub const MIN: Self = Self(i32::MIN);
    pub const MAX: Self = Self(i32::MAX);

    pub const fn from_bits(bits: i32) -> Self {
        Self(bits)
    }

    pub const fn to_bits(self) -> i32 {
        self.0
    }

    /// Converte inteiro saturando na faixa representável.
    pub const fn from_int(value: i32) -> Self {
        if value > i32::MAX >> FRAC_BITS {
            Self::MAX
        } else if value < i32::MIN >> FRAC_BITS {
            Self::MIN
        } else {
            Self(value << FRAC_BITS)
        }
    }

    /// Converte um f32 na borda (render/Luau); NaN e fora da faixa são erro.
    pub fn from_f32(value: f32) -> Result<Self, FixedError> {
        if value.is_nan() {
            return Err(FixedError::Nan);
        }
        let scaled = f64::from(value) * f64::from(1u32 << FRAC_BITS);
        if scaled > f64::from(i32::MAX) || scaled < f64::from(i32::MIN) {
            return Err(FixedError::OutOfRange);
        }
        Ok(Self(scaled.round() as i32))
    }

    pub fn to_f32(self) -> f32 {
        self.0 as f32 / (1u32 << FRAC_BITS) as f32
    }

    pub fn to_f64(self) -> f64 {
        f64::from(self.0) / f64::from(1u32 << FRAC_BITS)
    }

    /// Parte inteira, arredondando para baixo (floor), como coordenadas.
    pub const fn to_int(self) -> i32 {
        self.0 >> FRAC_BITS
    }

    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        self.0.checked_add(rhs.0).map(Self)
    }

    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.0.checked_sub(rhs.0).map(Self)
    }

    pub fn checked_mul(self, rhs: Self) -> Option<Self> {
        let product = i64::from(self.0) * i64::from(rhs.0);
        i32::try_from(round_shift(product, FRAC_BITS))
            .ok()
            .map(Self)
    }

    pub fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.0 == 0 {
            return None;
        }
        let numerator = i64::from(self.0) << FRAC_BITS;
        i32::try_from(round_div(numerator, i64::from(rhs.0)))
            .ok()
            .map(Self)
    }

    pub const fn abs(self) -> Self {
        Self(self.0.saturating_abs())
    }

    pub const fn signum(self) -> Self {
        if self.0 < 0 {
            Self(-Self::ONE.0)
        } else if self.0 > 0 {
            Self::ONE
        } else {
            Self::ZERO
        }
    }

    pub const fn min(self, other: Self) -> Self {
        if self.0 < other.0 { self } else { other }
    }

    pub const fn max(self, other: Self) -> Self {
        if self.0 > other.0 { self } else { other }
    }

    /// Raiz quadrada inteira; negativo satura em zero (erro explícito em
    /// `checked_sqrt`).
    pub fn sqrt(self) -> Self {
        self.checked_sqrt().unwrap_or(Self::ZERO)
    }

    pub fn checked_sqrt(self) -> Option<Self> {
        if self.0 < 0 {
            return None;
        }
        // sqrt(raw / 2^16) * 2^16 = isqrt(raw) * 2^8.
        let root = isqrt(u64::from(self.0 as u32));
        Some(Self(i32::try_from(root << 8).ok()?))
    }

    /// Seno e cosseno por CORDIC, ângulo em radianos Q16.16.
    pub fn sin_cos(self) -> (Self, Self) {
        let mut angle = self.0.rem_euclid(TWO_PI);
        if angle > PI {
            angle -= TWO_PI;
        }
        let mut negate = false;
        if angle > HALF_PI {
            angle -= PI;
            negate = true;
        } else if angle < -HALF_PI {
            angle += PI;
            negate = true;
        }

        let (mut x, mut y) = (CORDIC_K, 0);
        let mut z = angle;
        for (i, &atan) in ATAN.iter().enumerate() {
            let x_shift = x >> i;
            let y_shift = y >> i;
            if z >= 0 {
                x -= y_shift;
                y += x_shift;
                z -= atan;
            } else {
                x += y_shift;
                y -= x_shift;
                z += atan;
            }
        }
        if negate {
            x = -x;
            y = -y;
        }
        (Self(y), Self(x))
    }

    pub fn sin(self) -> Self {
        self.sin_cos().0
    }

    pub fn cos(self) -> Self {
        self.sin_cos().1
    }
}

impl Add for Fixed {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }
}

impl Sub for Fixed {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }
}

impl Mul for Fixed {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.checked_mul(rhs)
            .unwrap_or(if (self.0 < 0) ^ (rhs.0 < 0) {
                Self::MIN
            } else {
                Self::MAX
            })
    }
}

impl Div for Fixed {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        self.checked_div(rhs).unwrap_or({
            if self.0 == 0 {
                Self::ZERO
            } else if (self.0 < 0) ^ (rhs.0 < 0) {
                Self::MIN
            } else {
                Self::MAX
            }
        })
    }
}

impl Neg for Fixed {
    type Output = Self;

    fn neg(self) -> Self {
        Self(self.0.saturating_neg())
    }
}

impl AddAssign for Fixed {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Fixed {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl MulAssign for Fixed {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

fn round_shift(value: i64, bits: u32) -> i64 {
    let half = 1i64 << (bits - 1);
    if value >= 0 {
        (value + half) >> bits
    } else {
        -((-value + half) >> bits)
    }
}

fn round_div(numerator: i64, denominator: i64) -> i64 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    if remainder.abs() * 2 >= denominator.abs() {
        if (numerator < 0) != (denominator < 0) {
            quotient - 1
        } else {
            quotient + 1
        }
    } else {
        quotient
    }
}

fn isqrt(value: u64) -> u64 {
    if value < 2 {
        return value;
    }
    let mut x = value;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + value / x) / 2;
    }
    x
}

const PI: i32 = 205_887;
const HALF_PI: i32 = 102_944;
const TWO_PI: i32 = 411_775;
/// 1 / 1.646760258 em Q16.16 (ganho do CORDIC).
const CORDIC_K: i32 = 39_798;
/// atan(2^-i) em Q16.16, i = 0..15.
const ATAN: [i32; 16] = [
    51_472, 30_387, 16_055, 8_149, 4_091, 2_047, 1_024, 512, 256, 128, 64, 32, 16, 8, 4, 2,
];
