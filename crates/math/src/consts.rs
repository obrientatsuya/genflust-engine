//! Constantes CORDIC por backend (Q16.16/Q32.32).

use crate::Raw;

#[cfg(not(feature = "q32"))]
pub(super) const PI: Raw = 205_887;
#[cfg(not(feature = "q32"))]
pub(super) const HALF_PI: Raw = 102_944;
#[cfg(not(feature = "q32"))]
pub(super) const TWO_PI: Raw = 411_775;
#[cfg(not(feature = "q32"))]
pub(super) const CORDIC_K: Raw = 39_798;
#[cfg(not(feature = "q32"))]
pub(super) const ATAN: [Raw; 16] = [
    51_472, 30_387, 16_055, 8_149, 4_091, 2_047, 1_024, 512, 256, 128, 64, 32, 16, 8, 4, 2,
];

#[cfg(feature = "q32")]
pub(super) const PI: Raw = 13_493_037_705;
#[cfg(feature = "q32")]
pub(super) const HALF_PI: Raw = 6_746_518_852;
#[cfg(feature = "q32")]
pub(super) const TWO_PI: Raw = 26_986_075_409;
#[cfg(feature = "q32")]
pub(super) const CORDIC_K: Raw = 2_608_131_496;
#[cfg(feature = "q32")]
pub(super) const ATAN: [Raw; 32] = [
    3_373_259_426,
    1_991_351_318,
    1_052_175_346,
    534_100_635,
    268_086_748,
    134_174_063,
    67_103_403,
    33_553_749,
    16_777_131,
    8_388_597,
    4_194_303,
    2_097_152,
    1_048_576,
    524_288,
    262_144,
    131_072,
    65_536,
    32_768,
    16_384,
    8_192,
    4_096,
    2_048,
    1_024,
    512,
    256,
    128,
    64,
    32,
    16,
    8,
    4,
    2,
];
