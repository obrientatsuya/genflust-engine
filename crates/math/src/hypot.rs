//! `hypot` em ponto fixo: |(x, y)| = sqrt(x² + y²) sem saturar o quadrado.

use crate::{Fixed, Raw};

impl Fixed {
    /// Comprimento do vetor `(self, other)`. O quadrado é somado em inteiro
    /// largo (u128) para não saturar quando |x| ou |y| > 181 (Q16.16), o que
    /// acontecia com `dx * dx + dy * dy` e distorcia a normalização do raycast.
    /// Comprimentos acima de `Fixed::MAX` saturam no próprio `Fixed::MAX`.
    pub fn hypot(self, other: Self) -> Self {
        let ax = i128::from(self.0 as i64).unsigned_abs();
        let ay = i128::from(other.0 as i64).unsigned_abs();
        let sum = ax.saturating_mul(ax).saturating_add(ay.saturating_mul(ay));
        let root = isqrt_u128(sum);
        Self(Raw::try_from(root).unwrap_or(Raw::MAX))
    }
}

fn isqrt_u128(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hypot_matches_exact_triples_and_scales() {
        let three = Fixed::from_int(3);
        let four = Fixed::from_int(4);
        assert_eq!(three.hypot(four), Fixed::from_int(5));
        assert_eq!(
            Fixed::from_int(3000).hypot(Fixed::from_int(4000)),
            Fixed::from_int(5000)
        );
        assert_eq!(
            Fixed::from_int(1000).hypot(Fixed::ZERO),
            Fixed::from_int(1000)
        );
        assert_eq!(Fixed::ZERO.hypot(Fixed::ZERO), Fixed::ZERO);
    }
}
