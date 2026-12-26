//! Boxes along the axes.

use crate::Coordinate;
use core::error::Error;
use core::fmt;

/// How many axes a box may have.
///
/// The sum of three squared distances is sure to fit `u128`. More axes are refused when the program is compiled.
pub const AXES_MAX: usize = 3;

/// Why two corners do not make a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxError {
    /// The lower corner is above the upper one.
    Inverted {
        /// The first axis where it is, counted from zero.
        axis: usize,
    },
    /// A coordinate is below [`Coordinate::COORDINATE_MIN`] or above [`Coordinate::COORDINATE_MAX`].
    OutOfRange {
        /// The first axis where one is, counted from zero.
        axis: usize,
    },
}

impl fmt::Display for BoxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inverted { axis } => write!(f, "the lower corner is above the upper one on axis {axis}"),
            Self::OutOfRange { axis } => write!(f, "a coordinate on axis {axis} is out of range"),
        }
    }
}

impl Error for BoxError {}

/// A box along the axes, with its faces: `D` axes and coordinates of type `C`.
///
/// The lower corner is never above the upper one, and every coordinate is in the range of [`Coordinate`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Aabb<C, const D: usize> {
    min: [C; D],
    max: [C; D],
}

impl<C: Coordinate, const D: usize> Aabb<C, D> {
    /// The box between a lower and an upper corner.
    ///
    /// # Errors
    ///
    /// [`BoxError::OutOfRange`] for a coordinate beyond the limits of [`Coordinate`], [`BoxError::Inverted`] where
    /// `min` is above `max`.
    pub fn new(min: [C; D], max: [C; D]) -> Result<Self, BoxError> {
        const {
            assert!(D >= 1, "a box has at least one axis");
            assert!(D <= AXES_MAX, "a box has at most AXES_MAX axes");
        }
        let range = C::COORDINATE_MIN..=C::COORDINATE_MAX;
        for (axis, (low, high)) in min.iter().zip(&max).enumerate() {
            if !range.contains(low) || !range.contains(high) {
                return Err(BoxError::OutOfRange { axis });
            }
            if low > high {
                return Err(BoxError::Inverted { axis });
            }
        }
        Ok(Self { min, max })
    }

    /// The box that is a single point.
    ///
    /// # Errors
    ///
    /// [`BoxError::OutOfRange`] for a coordinate beyond the limits of [`Coordinate`].
    pub fn point(at: [C; D]) -> Result<Self, BoxError> {
        Self::new(at, at)
    }

    /// The lower corner.
    pub fn min(&self) -> [C; D] {
        self.min
    }

    /// The upper corner.
    pub fn max(&self) -> [C; D] {
        self.max
    }

    /// Whether the two boxes share at least one point. Boxes that only touch do.
    pub fn meets(&self, other: &Self) -> bool {
        (0..D).all(|axis| self.min[axis] <= other.max[axis] && other.min[axis] <= self.max[axis])
    }

    /// The square of the distance between the closest points of the two boxes; zero when they meet.
    pub fn distance_squared(&self, other: &Self) -> u128 {
        (0..D)
            .map(|axis| {
                let gap = if self.min[axis] > other.max[axis] {
                    self.min[axis].above(other.max[axis])
                } else if other.min[axis] > self.max[axis] {
                    other.min[axis].above(self.max[axis])
                } else {
                    0
                };
                square(gap)
            })
            .sum()
    }

    /// The smallest box around both.
    pub(crate) fn around(&self, other: &Self) -> Self {
        Self {
            min: core::array::from_fn(|axis| self.min[axis].min(other.min[axis])),
            max: core::array::from_fn(|axis| self.max[axis].max(other.max[axis])),
        }
    }

    /// The centre along one axis, times two.
    pub(crate) fn doubled_centre(&self, axis: usize) -> i64 {
        self.min[axis].doubled_centre(self.max[axis])
    }
}

/// The square, which always fits.
pub(crate) fn square(length: u64) -> u128 {
    u128::from(length) * u128::from(length)
}
