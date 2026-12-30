//! Matemática determinística com backend opcional (ENG-12-05): Q16.16 (`i32`,
//! default compatível) ou Q32.32 (`i64`, feature `q32`, alinhado ao pixm-net).
//! Operadores saturam; `checked_*` distinguem overflow; nada de float no hot path.

#[cfg(feature = "q32")]
pub type Raw = i64;
#[cfg(not(feature = "q32"))]
pub type Raw = i32;
#[cfg(feature = "q32")]
type Wide = i128;
#[cfg(not(feature = "q32"))]
type Wide = i64;

/// Bits fracionários do backend ativo (16 ou 32).
#[cfg(feature = "q32")]
pub const FRAC_BITS: u32 = 32;
#[cfg(not(feature = "q32"))]
pub const FRAC_BITS: u32 = 16;

/// Id do backend para snapshots/handshake de rede.
pub const BACKEND_ID: &str = if cfg!(feature = "q32") {
    "q32_32"
} else {
    "q16_16"
};

/// Timestep fixo de 60 Hz no backend ativo.
#[cfg(feature = "q32")]
pub const TICK_DT: Fixed = Fixed::from_bits(71_582_788);
#[cfg(not(feature = "q32"))]
pub const TICK_DT: Fixed = Fixed::from_bits(1092);

/// Número de ponto fixo no backend ativo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Fixed(Raw);

/// Falha de conversão na borda (NaN ou fora da faixa).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedError {
    Nan,
    OutOfRange,
}

impl Fixed {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1 << FRAC_BITS);
    pub const MIN: Self = Self(Raw::MIN);
    pub const MAX: Self = Self(Raw::MAX);

    pub const fn from_bits(bits: Raw) -> Self {
        Self(bits)
    }

    pub const fn to_bits(self) -> Raw {
        self.0
    }

    /// Converte inteiro saturando na faixa representável.
    pub const fn from_int(value: i32) -> Self {
        let v = value as Raw;
        let max = Raw::MAX >> FRAC_BITS;
        let min = Raw::MIN >> FRAC_BITS;
        if v > max {
            Self::MAX
        } else if v < min {
            Self::MIN
        } else {
            Self(v << FRAC_BITS)
        }
    }

    /// Converte um f32 na borda (render/Luau); NaN e fora da faixa são erro.
    pub fn from_f32(value: f32) -> Result<Self, FixedError> {
        if value.is_nan() {
            return Err(FixedError::Nan);
        }
        Self::from_f64(f64::from(value))
    }

    /// Converte um f64 na borda; NaN e fora da faixa são erro.
    pub fn from_f64(value: f64) -> Result<Self, FixedError> {
        if value.is_nan() {
            return Err(FixedError::Nan);
        }
        let scale = (1u64 << FRAC_BITS) as f64;
        let scaled = value * scale;
        if scaled > Raw::MAX as f64 || scaled < Raw::MIN as f64 {
            return Err(FixedError::OutOfRange);
        }
        Ok(Self(scaled.round() as Raw))
    }

    pub fn to_f32(self) -> f32 {
        self.to_f64() as f32
    }

    pub fn to_f64(self) -> f64 {
        self.0 as f64 / (1u64 << FRAC_BITS) as f64
    }

    /// Parte inteira (piso), como coordenadas e indices.
    #[cfg(not(feature = "q32"))]
    pub fn to_int(self) -> i32 {
        self.0 >> FRAC_BITS
    }
    #[cfg(feature = "q32")]
    pub fn to_int(self) -> i32 {
        (self.0 >> FRAC_BITS) as i32
    }

    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        self.0.checked_add(rhs.0).map(Self)
    }

    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.0.checked_sub(rhs.0).map(Self)
    }

    pub fn checked_mul(self, rhs: Self) -> Option<Self> {
        let product = Wide::from(self.0) * Wide::from(rhs.0);
        Raw::try_from(round_shift(product, FRAC_BITS))
            .ok()
            .map(Self)
    }

    pub fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.0 == 0 {
            return None;
        }
        let numerator = Wide::from(self.0) << FRAC_BITS;
        let denominator = Wide::from(rhs.0);
        Raw::try_from(round_div(numerator, denominator))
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

    /// Raiz quadrada; negativo satura em zero (`checked_sqrt` devolve None).
    pub fn sqrt(self) -> Self {
        self.checked_sqrt().unwrap_or(Self::ZERO)
    }

    #[cfg(not(feature = "q32"))]
    pub fn checked_sqrt(self) -> Option<Self> {
        if self.0 < 0 {
            return None;
        }
        // Q16.16: isqrt(raw) << 8 (comportamento preservado dos goldens).
        let root = isqrt(u64::from(self.0 as u32));
        Some(Self(i32::try_from(root << 8).ok()?))
    }

    #[cfg(feature = "q32")]
    pub fn checked_sqrt(self) -> Option<Self> {
        if self.0 < 0 {
            return None;
        }
        // Q32.32: isqrt(raw << 32) = sqrt(raw / 2^32) * 2^32.
        let n = (self.0 as u128) << FRAC_BITS;
        i64::try_from(isqrt_u128(n)).ok().map(Self)
    }

    /// Seno e cosseno por CORDIC (mesmas constantes/iterações do backend).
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

mod ops;

fn round_shift(value: Wide, bits: u32) -> Wide {
    let half = (1 as Wide) << (bits - 1);
    if value >= 0 {
        (value + half) >> bits
    } else {
        -((-value + half) >> bits)
    }
}

fn round_div(numerator: Wide, denominator: Wide) -> Wide {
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

#[cfg(not(feature = "q32"))]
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

#[cfg(feature = "q32")]
fn isqrt_u128(value: u128) -> u128 {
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

mod consts;
use consts::{ATAN, CORDIC_K, HALF_PI, PI, TWO_PI};

mod hypot;

#[cfg(feature = "serde")]
mod serde_impl;
