//! Vectors: their operations and their limits.

use gw_math::{Real, UnitError, Vec2, Vec3};

#[test]
fn products_of_vectors() {
    let (a, b) = (Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, -5.0, 6.0));
    assert_eq!(a.dot(b), 12.0);
    assert_eq!(a.cross(b), Vec3::new(27.0, 6.0, -13.0));
    assert_eq!(Vec2::new(1.0, 2.0).cross(Vec2::new(3.0, 4.0)), -2.0);
    assert_eq!(Vec2::new(1.0_f32, 2.0).dot(Vec2::new(3.0, 4.0)), 11.0);
}

#[test]
fn arithmetic_goes_component_by_component() {
    let (mut a, b) = (Vec2::new(1.0, 2.0), Vec2::new(0.5, -1.0));
    assert_eq!(-(a + b - b * 2.0) / 0.5, Vec2::new(-1.0, -6.0));
    a += b;
    a -= b * 3.0;
    a *= 4.0;
    a /= 2.0;
    assert_eq!(a, Vec2::new(0.0, 8.0));
}

/// Lengths far beyond what a square can hold.
fn extreme_lengths<T: Real>(huge: T, tiny: T) {
    let (three, four, five) = (T::TWO + T::ONE, T::TWO + T::TWO, T::TWO + T::TWO + T::ONE);
    let expected = Vec2::new(three / five, four / five);
    for scale in [T::ONE, huge, tiny] {
        let v = Vec2::new(three * scale, four * scale);
        assert_eq!(v.length(), five * scale, "the length of {v:?}");
        assert_eq!(v.normalized(), Ok(expected), "the direction of {v:?}");
        let v = Vec3::new(T::ZERO, -v.x, v.y);
        assert_eq!(v.length(), five * scale, "the length of {v:?}");
        assert_eq!(
            v.normalized(),
            Ok(Vec3::new(T::ZERO, -expected.x, expected.y)),
            "the direction of {v:?}"
        );
    }
}

#[test]
fn a_length_does_not_overflow_on_the_way() {
    extreme_lengths(f64::from_bits(0x7fa0_0000_0000_0000), f64::from_bits(1));
    extreme_lengths(f32::from_bits(0x7d00_0000), f32::from_bits(1));
}

#[test]
fn no_direction_without_a_length() {
    assert_eq!(Vec2::<f64>::ZERO.normalized(), Err(UnitError::ZeroLength));
    assert_eq!(Vec3::new(0.0, -0.0, 0.0_f32).normalized(), Err(UnitError::ZeroLength));
    assert_eq!(Vec3::new(1.0, f64::NAN, 0.0).normalized(), Err(UnitError::NotFinite));
    assert_eq!(
        Vec2::new(1.0, f64::NEG_INFINITY).normalized(),
        Err(UnitError::NotFinite)
    );
    assert_eq!(Vec2::<f64>::ZERO.length(), 0.0);
    assert_eq!(Vec2::new(1.0, f64::NEG_INFINITY).length(), f64::INFINITY);
    assert!(Vec2::new(1.0, f64::NAN).length().is_nan());
}
