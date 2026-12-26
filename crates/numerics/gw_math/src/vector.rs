//! Vectors of two and three numbers.

use crate::Real;
use core::error::Error;
use core::fmt;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// Why numbers do not give a direction or a rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitError {
    /// Every number is zero, so there is no direction.
    ZeroLength,
    /// A number is infinite or NaN.
    NotFinite,
    /// The length is not one, where numbers of length one were promised.
    NotUnitLength,
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroLength => "every number is zero, so there is no direction",
            Self::NotFinite => "a number is infinite or NaN",
            Self::NotUnitLength => "the length is not one",
        })
    }
}

impl Error for UnitError {}

/// Numbers with their length, all multiplied by a power of two that keeps the squares in range.
pub(crate) struct Measured<T, const N: usize> {
    numbers: [T; N],
    length: T,
    /// Turns a multiplied number back into the real one.
    back: T,
}

impl<T: Real, const N: usize> Measured<T, N> {
    pub(crate) fn new(numbers: [T; N]) -> Result<Self, UnitError> {
        let sum = sum_of_squares(numbers);
        if sum >= T::SQUARE_MIN && sum < T::INFINITY {
            return Ok(Self {
                numbers,
                length: sum.sqrt(),
                back: T::ONE,
            });
        }
        if !numbers.iter().all(|n| n.finite()) {
            return Err(UnitError::NotFinite);
        }
        if numbers.iter().all(|&n| n == T::ZERO) {
            return Err(UnitError::ZeroLength);
        }
        let (factor, back) = if sum < T::ONE {
            (T::LIFT, T::DROP)
        } else {
            (T::DROP, T::LIFT)
        };
        let numbers = numbers.map(|n| n * factor);
        Ok(Self {
            numbers,
            length: sum_of_squares(numbers).sqrt(),
            back,
        })
    }

    pub(crate) fn unit(self) -> [T; N] {
        self.numbers.map(|n| n / self.length)
    }
}

/// The squares added from first to last.
fn sum_of_squares<T: Real, const N: usize>(numbers: [T; N]) -> T {
    let mut squares = numbers.map(|n| n * n).into_iter();
    let first = squares.next().unwrap_or(T::ZERO);
    squares.fold(first, |sum, square| sum + square)
}

fn length<T: Real, const N: usize>(numbers: [T; N]) -> T {
    match Measured::new(numbers) {
        Ok(measured) => measured.length * measured.back,
        Err(UnitError::ZeroLength) => T::ZERO,
        // infinity or NaN, as the numbers have it
        Err(_) => numbers.iter().fold(T::ZERO, |sum, n| sum + n.magnitude()),
    }
}

macro_rules! vector {
    ($(#[$doc:meta])* $name:ident, $count:literal, $($axis:ident),+) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct $name<T> {
            $(#[doc = concat!("The ", stringify!($axis), " component.")] pub $axis: T,)+
        }

        impl<T> $name<T> {
            /// The vector with these components.
            pub const fn new($($axis: T),+) -> Self {
                Self { $($axis),+ }
            }
        }

        impl<T: Real> $name<T> {
            /// The vector whose components are all zero.
            pub const ZERO: Self = Self { $($axis: T::ZERO),+ };

            /// The squared length: the squares added in the order of the components.
            #[must_use]
            pub fn length_squared(self) -> T {
                self.dot(self)
            }

            /// The length.
            ///
            /// Squares that would overflow or underflow are avoided, so only a length beyond the largest number of
            /// `T` is infinite.
            #[must_use]
            pub fn length(self) -> T {
                length(self.into())
            }

            /// The vector of length one in the same direction.
            ///
            /// # Errors
            ///
            /// [`UnitError::ZeroLength`] for the zero vector, [`UnitError::NotFinite`] for an infinity or a NaN.
            pub fn normalized(self) -> Result<Self, UnitError> {
                Measured::new(self.into()).map(|measured| measured.unit().into())
            }
        }

        impl<T> From<[T; $count]> for $name<T> {
            fn from([$($axis),+]: [T; $count]) -> Self {
                Self { $($axis),+ }
            }
        }

        impl<T> From<$name<T>> for [T; $count] {
            fn from(v: $name<T>) -> Self {
                [$(v.$axis),+]
            }
        }

        impl<T: Real> Add for $name<T> {
            type Output = Self;
            fn add(self, other: Self) -> Self {
                Self { $($axis: self.$axis + other.$axis),+ }
            }
        }

        impl<T: Real> Sub for $name<T> {
            type Output = Self;
            fn sub(self, other: Self) -> Self {
                Self { $($axis: self.$axis - other.$axis),+ }
            }
        }

        impl<T: Real> Mul<T> for $name<T> {
            type Output = Self;
            fn mul(self, factor: T) -> Self {
                Self { $($axis: self.$axis * factor),+ }
            }
        }

        impl<T: Real> Div<T> for $name<T> {
            type Output = Self;
            /// Divides each component; it does not multiply by a rounded reciprocal.
            fn div(self, divisor: T) -> Self {
                Self { $($axis: self.$axis / divisor),+ }
            }
        }

        impl<T: Real> Neg for $name<T> {
            type Output = Self;
            fn neg(self) -> Self {
                Self { $($axis: -self.$axis),+ }
            }
        }

        impl<T: Real> AddAssign for $name<T> {
            fn add_assign(&mut self, other: Self) {
                *self = *self + other;
            }
        }

        impl<T: Real> SubAssign for $name<T> {
            fn sub_assign(&mut self, other: Self) {
                *self = *self - other;
            }
        }

        impl<T: Real> MulAssign<T> for $name<T> {
            fn mul_assign(&mut self, factor: T) {
                *self = *self * factor;
            }
        }

        impl<T: Real> DivAssign<T> for $name<T> {
            fn div_assign(&mut self, divisor: T) {
                *self = *self / divisor;
            }
        }
    };
}

vector! {
    /// A vector in the plane.
    Vec2, 2, x, y
}

vector! {
    /// A vector in space.
    Vec3, 3, x, y, z
}

impl<T: Real> Vec2<T> {
    /// The dot product, `x*x + y*y`.
    #[must_use]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y
    }

    /// The z component of the cross product of the two vectors in space, `x*y - y*x`.
    ///
    /// Its sign is rounded like any other number. A decision about left and right needs whole numbers.
    #[must_use]
    pub fn cross(self, other: Self) -> T {
        self.x * other.y - self.y * other.x
    }
}

impl<T: Real> Vec3<T> {
    /// The dot product, `(x*x + y*y) + z*z`.
    #[must_use]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// The cross product, by the right-hand rule.
    #[must_use]
    pub fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }
}
