//! Rotations in space.

use crate::vector::Measured;
use crate::{Mat3, Real, UnitError, Vec3};
use core::ops::Mul;

/// A rotation in space, as a quaternion of length one.
///
/// The length is one at all times but for rounding: a product is brought back to length one, so rotations can be
/// chained without end. `q` and `-q` are the same rotation and compare as different.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitQuaternion<T> {
    w: T,
    v: Vec3<T>,
}

impl<T: Real> UnitQuaternion<T> {
    /// The rotation that turns nothing.
    pub const IDENTITY: Self = Self {
        w: T::ONE,
        v: Vec3::ZERO,
    };

    /// The quaternion of length one in the direction of `w + xi + yj + zk`.
    ///
    /// # Errors
    ///
    /// [`UnitError::ZeroLength`] when all four are zero, [`UnitError::NotFinite`] for an infinity or a NaN.
    pub fn normalized(w: T, x: T, y: T, z: T) -> Result<Self, UnitError> {
        Measured::new([w, x, y, z]).map(|measured| Self::from_array(measured.unit()))
    }

    /// The quaternion with exactly these numbers, `[w, x, y, z]`, as [`parts`](Self::parts) gave them.
    ///
    /// Nothing is rounded, so a stored rotation comes back with the same bits.
    ///
    /// # Errors
    ///
    /// [`UnitError::NotFinite`] for an infinity or a NaN. [`UnitError::NotUnitLength`] when the squared length is
    /// further from one than 2^-48 (`f64`) or 2^-19 (`f32`), which no quaternion of this type is.
    pub fn from_parts(parts: [T; 4]) -> Result<Self, UnitError> {
        if !parts.iter().all(|part| part.finite()) {
            return Err(UnitError::NotFinite);
        }
        let quaternion = Self::from_array(parts);
        if (quaternion.length_squared() - T::ONE).magnitude() > T::UNIT_TOLERANCE {
            return Err(UnitError::NotUnitLength);
        }
        Ok(quaternion)
    }

    /// The rotation about `axis` by `angle` in radians, counterclockwise when the axis points at the viewer.
    ///
    /// The axis may have any length but zero.
    ///
    /// # Errors
    ///
    /// [`UnitError::ZeroLength`] for the zero axis, [`UnitError::NotFinite`] for an infinity or a NaN in the axis or
    /// the angle.
    pub fn from_axis_angle(axis: Vec3<T>, angle: T) -> Result<Self, UnitError> {
        if !angle.finite() {
            return Err(UnitError::NotFinite);
        }
        let axis = axis.normalized()?;
        let (sine, cosine) = (angle * T::HALF).sine_cosine();
        Ok(Self {
            w: cosine,
            v: axis * sine,
        })
    }

    /// The four numbers `[w, x, y, z]`.
    #[must_use]
    pub fn parts(self) -> [T; 4] {
        [self.w, self.v.x, self.v.y, self.v.z]
    }

    /// The rotation back.
    #[must_use]
    pub fn inverse(self) -> Self {
        Self { w: self.w, v: -self.v }
    }

    /// The vector turned by this rotation.
    ///
    /// Computed as `(p + t*w) + v x t` with `t = (v x p)*2`.
    #[must_use]
    pub fn rotate(self, p: Vec3<T>) -> Vec3<T> {
        let t = self.v.cross(p) * T::TWO;
        p + t * self.w + self.v.cross(t)
    }

    /// The matrix of the same rotation.
    #[must_use]
    pub fn to_matrix(self) -> Mat3<T> {
        let Self { w, v: Vec3 { x, y, z } } = self;
        let twice = |a: T| T::TWO * a;
        Mat3::from_rows([
            Vec3::new(
                T::ONE - twice(y * y + z * z),
                twice(x * y - w * z),
                twice(x * z + w * y),
            ),
            Vec3::new(
                twice(x * y + w * z),
                T::ONE - twice(x * x + z * z),
                twice(y * z - w * x),
            ),
            Vec3::new(
                twice(x * z - w * y),
                twice(y * z + w * x),
                T::ONE - twice(x * x + y * y),
            ),
        ])
    }

    fn from_array([w, x, y, z]: [T; 4]) -> Self {
        Self {
            w,
            v: Vec3::new(x, y, z),
        }
    }

    fn length_squared(self) -> T {
        self.w * self.w + self.v.length_squared()
    }
}

impl<T: Real> Default for UnitQuaternion<T> {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl<T: Real> Mul for UnitQuaternion<T> {
    type Output = Self;

    /// The rotation that turns by `other` first, then by `self`.
    fn mul(self, other: Self) -> Self {
        let w = self.w * other.w - self.v.dot(other.v);
        let v = other.v * self.w + self.v * other.w + self.v.cross(other.v);
        let product = Self { w, v };
        // both lengths are one but for rounding, so this is neither zero nor infinite
        let length = product.length_squared().sqrt();
        Self {
            w: w / length,
            v: v / length,
        }
    }
}
