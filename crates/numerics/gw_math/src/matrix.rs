//! Matrices of three rows and three columns.

use crate::{Real, Vec3};
use core::error::Error;
use core::fmt;
use core::ops::{Add, Mul, Sub};

/// The matrix has no inverse that its number type can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SingularMatrix;

impl fmt::Display for SingularMatrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the matrix has no inverse in the range of its numbers")
    }
}

impl Error for SingularMatrix {}

/// A matrix of three rows and three columns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mat3<T> {
    /// The rows, from the top.
    pub rows: [Vec3<T>; 3],
}

impl<T: Real> Mat3<T> {
    /// The matrix that changes nothing.
    pub const IDENTITY: Self = Self::diagonal(Vec3::new(T::ONE, T::ONE, T::ONE));

    /// The matrix with these rows.
    #[must_use]
    pub const fn from_rows(rows: [Vec3<T>; 3]) -> Self {
        Self { rows }
    }

    /// The matrix with these columns.
    #[must_use]
    pub const fn from_columns([a, b, c]: [Vec3<T>; 3]) -> Self {
        Self {
            rows: [
                Vec3::new(a.x, b.x, c.x),
                Vec3::new(a.y, b.y, c.y),
                Vec3::new(a.z, b.z, c.z),
            ],
        }
    }

    /// The matrix with these numbers on the diagonal and zeros elsewhere.
    #[must_use]
    pub const fn diagonal(numbers: Vec3<T>) -> Self {
        let zero = T::ZERO;
        Self {
            rows: [
                Vec3::new(numbers.x, zero, zero),
                Vec3::new(zero, numbers.y, zero),
                Vec3::new(zero, zero, numbers.z),
            ],
        }
    }

    /// The matrix with rows and columns exchanged; for a rotation, the rotation back.
    #[must_use]
    pub const fn transposed(self) -> Self {
        Self::from_columns(self.rows)
    }

    /// The determinant, `a . (b x c)` of the rows.
    #[must_use]
    pub fn determinant(self) -> T {
        let [a, b, c] = self.rows;
        a.dot(b.cross(c))
    }

    /// The matrix that undoes this one, each number divided by the determinant.
    ///
    /// # Errors
    ///
    /// [`SingularMatrix`] when the determinant is zero, or when it or a number of the result is out of range.
    pub fn inverse(self) -> Result<Self, SingularMatrix> {
        let [a, b, c] = self.rows;
        let determinant = self.determinant();
        if determinant == T::ZERO || !determinant.finite() {
            return Err(SingularMatrix);
        }
        let columns = [b.cross(c), c.cross(a), a.cross(b)].map(|column| column / determinant);
        if columns
            .iter()
            .all(|column| column.x.finite() && column.y.finite() && column.z.finite())
        {
            Ok(Self::from_columns(columns))
        } else {
            Err(SingularMatrix)
        }
    }
}

impl<T: Real> Mul<Vec3<T>> for Mat3<T> {
    type Output = Vec3<T>;

    /// The dot product of each row with the vector.
    fn mul(self, v: Vec3<T>) -> Vec3<T> {
        Vec3::from(self.rows.map(|row| row.dot(v)))
    }
}

impl<T: Real> Mul for Mat3<T> {
    type Output = Self;

    /// The dot product of each row of `self` with each column of `other`.
    fn mul(self, other: Self) -> Self {
        let columns = other.transposed();
        Self {
            rows: self.rows.map(|row| columns * row),
        }
    }
}

impl<T: Real> Mul<T> for Mat3<T> {
    type Output = Self;
    fn mul(self, factor: T) -> Self {
        Self {
            rows: self.rows.map(|row| row * factor),
        }
    }
}

impl<T: Real> Add for Mat3<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        let ([a, b, c], [d, e, f]) = (self.rows, other.rows);
        Self {
            rows: [a + d, b + e, c + f],
        }
    }
}

impl<T: Real> Sub for Mat3<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        let ([a, b, c], [d, e, f]) = (self.rows, other.rows);
        Self {
            rows: [a - d, b - e, c - f],
        }
    }
}
