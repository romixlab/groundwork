//! Fixed sequences of inputs, and one number that stands for all results.

use core::f64::consts::FRAC_PI_2;

/// The `SplitMix64` generator: the same numbers from the same seed, everywhere.
pub(crate) struct Sequence(u64);

impl Sequence {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(crate) fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Evenly spread over -2^`exponent` to 2^`exponent`.
    pub(crate) fn within(&mut self, exponent: i32) -> f64 {
        let whole = self.bits().cast_signed() >> 11;
        whole as f64 * f64::from_bits(((1023 + exponent - 52) as u64) << 52)
    }

    /// Any finite number: every exponent is as likely as every other.
    pub(crate) fn finite(&mut self) -> f64 {
        loop {
            let x = f64::from_bits(self.bits());
            if x.is_finite() {
                return x;
            }
        }
    }

    /// A multiple of pi/2 of up to 2^20 quarter turns, or one of its eight neighbours on either side.
    pub(crate) fn near_quarter_turn(&mut self) -> f64 {
        let bits = self.bits();
        let turns = (bits >> 43) as i32 - (1 << 20);
        // at zero turns the neighbours are the smallest numbers above zero
        let multiple = (f64::from(turns) * FRAC_PI_2).to_bits().max(8);
        f64::from_bits(multiple + (bits & 0xf) - 8)
    }
}

/// Folds results into one number, which changes when a bit of any of them does.
pub(crate) struct Digest(u64);

impl Digest {
    pub(crate) fn new() -> Self {
        Self(0)
    }

    pub(crate) fn add(&mut self, bits: u64) {
        self.0 = (self.0.rotate_left(5) ^ bits).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    pub(crate) fn value(&self) -> u64 {
        self.0
    }
}
