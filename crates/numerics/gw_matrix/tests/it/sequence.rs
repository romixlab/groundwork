//! Fixed sequences of numbers, and one number that stands for all bits of a result.

/// The `SplitMix64` generator: the same numbers from the same seed, everywhere.
pub(crate) struct Sequence(u64);

impl Sequence {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A whole number from zero up to, but not including, `end`.
    pub(crate) fn below(&mut self, end: usize) -> usize {
        (self.bits() % end as u64) as usize
    }

    /// A number from -1 up to, but not including, 1. It is a multiple of 2^-52, so nothing is rounded.
    pub(crate) fn number(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1_u64 << 52) as f64 - 1.0
    }

    pub(crate) fn numbers(&mut self, count: usize) -> Vec<f64> {
        (0..count).map(|_| self.number()).collect()
    }

    /// The numbers from zero up to `count`, in a mixed order.
    pub(crate) fn permutation(&mut self, count: usize) -> Vec<usize> {
        let mut list: Vec<usize> = (0..count).collect();
        for last in (1..count).rev() {
            list.swap(last, self.below(last + 1));
        }
        list
    }
}

/// Folds bits into one number, which changes when any of them does.
pub(crate) struct Digest(u64);

impl Digest {
    pub(crate) fn new() -> Self {
        Self(0)
    }

    pub(crate) fn add(&mut self, bits: u64) {
        self.0 = (self.0.rotate_left(5) ^ bits).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    pub(crate) fn add_numbers(&mut self, numbers: &[f64]) {
        self.add(numbers.len() as u64);
        for number in numbers {
            self.add(number.to_bits());
        }
    }

    pub(crate) fn add_indices(&mut self, indices: &[usize]) {
        self.add(indices.len() as u64);
        for &index in indices {
            self.add(index as u64);
        }
    }

    pub(crate) fn value(&self) -> u64 {
        self.0
    }
}
