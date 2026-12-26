//! No multiplication and addition are contracted to one fused operation.

use core::hint::black_box;
use gw_math::{Real, Vec2, Vec3};

/// Two numbers where the rounded `a*a` is exactly `b` and the exact one is not, hidden from the optimiser.
///
/// Each expression gets numbers of its own: a product that two expressions share is not fused.
fn check<T: Real>(a: T, b: T) {
    let (zero, one) = (T::ZERO, T::ONE);
    let hidden = || (black_box(a), black_box(b), black_box(one));
    let plain = |(a, b, _)| a * a - b;
    assert_eq!(plain(hidden()), zero, "a product and a difference");
    let first = |(a, b, one): (T, T, T)| Vec2::new(a, one).dot(Vec2::new(a, -b));
    assert_eq!(first(hidden()), zero, "the first product of a dot product");
    let second = |(a, b, one): (T, T, T)| Vec2::new(one, a).dot(Vec2::new(-b, a));
    assert_eq!(second(hidden()), zero, "the second product of a dot product");
    let first = |(a, b, one): (T, T, T)| Vec3::new(a, b, zero).cross(Vec3::new(one, a, zero)).z;
    assert_eq!(first(hidden()), zero, "a cross product");
}

#[test]
fn a_product_is_rounded_before_it_is_added() {
    check(1.0 + 1.0 / f64::from(1 << 30), 1.0 + 1.0 / f64::from(1 << 29));
    check(1.0 + 1.0 / (1 << 13) as f32, 1.0 + 1.0 / (1 << 12) as f32);
}
