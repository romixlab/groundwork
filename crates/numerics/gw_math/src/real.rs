//! The two float types the vectors are made of.

use core::fmt::Debug;
use core::ops::{Add, Div, Mul, Neg, Sub};

mod sealed {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A number a vector is made of: `f64` or `f32`.
///
/// No other type can implement it.
pub trait Real:
    sealed::Sealed
    + Copy
    + Debug
    + Default
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    /// Zero.
    const ZERO: Self;
    /// One.
    const ONE: Self;
    /// One half.
    const HALF: Self;
    /// Two.
    const TWO: Self;
    /// Infinity.
    const INFINITY: Self;
    /// A power of two that lifts tiny numbers to where their squares do not underflow.
    #[doc(hidden)]
    const LIFT: Self;
    /// The reciprocal of `LIFT`.
    #[doc(hidden)]
    const DROP: Self;
    /// The smallest sum of squares that is precise enough to take the root of.
    #[doc(hidden)]
    const SQUARE_MIN: Self;
    /// How far the squared length of a unit quaternion may be from one.
    #[doc(hidden)]
    const UNIT_TOLERANCE: Self;

    /// The square root, correctly rounded ([`sqrt`](crate::sqrt)).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The sine and the cosine ([`sin_cos`](crate::sin_cos)). For `f32` both are computed in `f64`, then rounded.
    #[must_use]
    fn sine_cosine(self) -> (Self, Self);
    /// The number without its sign.
    #[must_use]
    fn magnitude(self) -> Self;
    /// Neither infinite nor NaN.
    #[must_use]
    fn finite(self) -> bool;
}

impl Real for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const HALF: Self = 0.5;
    const TWO: Self = 2.0;
    const INFINITY: Self = Self::INFINITY;
    const LIFT: Self = Self::from_bits((1023 + 600) << 52);
    const DROP: Self = Self::from_bits((1023 - 600) << 52);
    const SQUARE_MIN: Self = Self::from_bits((1023 - 960) << 52);
    const UNIT_TOLERANCE: Self = Self::from_bits((1023 - 48) << 52);

    fn sqrt(self) -> Self {
        crate::sqrt(self)
    }
    fn sine_cosine(self) -> (Self, Self) {
        crate::sin_cos(self)
    }
    fn magnitude(self) -> Self {
        self.abs()
    }
    fn finite(self) -> bool {
        self.is_finite()
    }
}

impl Real for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const HALF: Self = 0.5;
    const TWO: Self = 2.0;
    const INFINITY: Self = Self::INFINITY;
    const LIFT: Self = Self::from_bits((127 + 100) << 23);
    const DROP: Self = Self::from_bits((127 - 100) << 23);
    const SQUARE_MIN: Self = Self::from_bits((127 - 100) << 23);
    const UNIT_TOLERANCE: Self = Self::from_bits((127 - 19) << 23);

    // An f64 has more than twice the bits of an f32 and two to spare, so rounding twice rounds correctly.
    fn sqrt(self) -> Self {
        crate::sqrt(f64::from(self)) as Self
    }
    fn sine_cosine(self) -> (Self, Self) {
        let (sine, cosine) = crate::sin_cos(f64::from(self));
        (sine as Self, cosine as Self)
    }
    fn magnitude(self) -> Self {
        self.abs()
    }
    fn finite(self) -> bool {
        self.is_finite()
    }
}
