//! Fixed sequences of boxes, and one number that stands for all answers.

use gw_spatial::{Aabb, Coordinate, Hit};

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

    /// A number from zero up to, but not including, `end`.
    pub(crate) fn below(&mut self, end: u64) -> u64 {
        self.bits() % end
    }

    /// A box with its lower corner within `spread` of zero and sides of at most `side`, cut at the limits of `C`.
    pub(crate) fn aabb<C: Coordinate + TryFrom<i128>, const D: usize>(&mut self, spread: u64, side: u64) -> Aabb<C, D> {
        let cut = |x: i128| {
            let limit = if x < 0 { C::COORDINATE_MIN } else { C::COORDINATE_MAX };
            C::try_from(x)
                .unwrap_or(limit)
                .clamp(C::COORDINATE_MIN, C::COORDINATE_MAX)
        };
        let corners: [(C, C); D] = core::array::from_fn(|_| {
            let low = i128::from(self.below(2 * spread + 1)) - i128::from(spread);
            (cut(low), cut(low + i128::from(self.below(side + 1))))
        });
        Aabb::new(corners.map(|c| c.0), corners.map(|c| c.1)).unwrap()
    }

    /// Items with ids that differ but are neither dense nor in order.
    pub(crate) fn items<C: Coordinate + TryFrom<i128>, const D: usize>(
        &mut self,
        count: u32,
        spread: u64,
        side: u64,
    ) -> Vec<(Aabb<C, D>, u32)> {
        // an odd factor maps the numbers one to one
        (0..count)
            .map(|n| (self.aabb(spread, side), n.wrapping_mul(0x9e37_79b1)))
            .collect()
    }

    pub(crate) fn shuffle<T>(&mut self, list: &mut [T]) {
        for last in (1..list.len()).rev() {
            list.swap(last, self.below(last as u64 + 1) as usize);
        }
    }
}

/// Folds answers into one number, which changes when any of them does.
pub(crate) struct Digest(u64);

impl Digest {
    pub(crate) fn new() -> Self {
        Self(0)
    }

    pub(crate) fn add(&mut self, bits: u64) {
        self.0 = (self.0.rotate_left(5) ^ bits).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    pub(crate) fn add_ids(&mut self, ids: &[u32]) {
        self.add(ids.len() as u64);
        for &id in ids {
            self.add(id.into());
        }
    }

    pub(crate) fn add_hits(&mut self, hits: &[Hit<u32>]) {
        self.add(hits.len() as u64);
        for hit in hits {
            self.add(hit.id.into());
            self.add(hit.distance_squared as u64);
            self.add((hit.distance_squared >> 64) as u64);
        }
    }

    pub(crate) fn value(&self) -> u64 {
        self.0
    }
}
