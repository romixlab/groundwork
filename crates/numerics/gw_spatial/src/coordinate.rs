//! The integer types a box can have.

use core::fmt::Debug;

/// The arithmetic of a coordinate; out of reach for other crates, so no other type can break the bounds on overflow.
pub trait Arithmetic: Copy + Ord + Debug {
    /// How far `self` is above `low`.
    fn above(self, low: Self) -> u64;

    /// The centre between two coordinates in range, times two.
    fn doubled_centre(self, other: Self) -> i64;
}

/// An integer type for the coordinates of a box: `i32` or `i64`.
pub trait Coordinate: Arithmetic {
    /// The lowest coordinate that a box may have.
    const COORDINATE_MIN: Self;
    /// The highest coordinate that a box may have.
    const COORDINATE_MAX: Self;
}

impl Arithmetic for i32 {
    fn above(self, low: Self) -> u64 {
        self.abs_diff(low).into()
    }

    fn doubled_centre(self, other: Self) -> i64 {
        i64::from(self) + i64::from(other)
    }
}

impl Coordinate for i32 {
    const COORDINATE_MIN: Self = Self::MIN;
    const COORDINATE_MAX: Self = Self::MAX;
}

impl Arithmetic for i64 {
    fn above(self, low: Self) -> u64 {
        self.abs_diff(low)
    }

    fn doubled_centre(self, other: Self) -> i64 {
        self + other
    }
}

/// Two coordinates add up within `i64`, and three squared differences within `u128`.
impl Coordinate for i64 {
    const COORDINATE_MIN: Self = -Self::COORDINATE_MAX;
    const COORDINATE_MAX: Self = (1 << 62) - 1;
}
