//! What a box is, and the edges of its arithmetic.

use gw_spatial::{Aabb, BoxError, Coordinate};

const I64_MAX: i64 = i64::COORDINATE_MAX;

#[test]
fn a_box_keeps_its_corners() {
    let bounds = Aabb::new([-3, 4, 0], [-3, 9, 1]).unwrap();
    assert_eq!((bounds.min(), bounds.max()), ([-3, 4, 0], [-3, 9, 1]));
    assert_eq!(Aabb::point([7_i64]), Aabb::new([7], [7]));
}

#[test]
fn an_inverted_box_is_refused() {
    assert_eq!(Aabb::new([0, 1], [0, 0]), Err(BoxError::Inverted { axis: 1 }));
    assert_eq!(Aabb::new([1_i64, 1, 1], [0, 0, 0]), Err(BoxError::Inverted { axis: 0 }));
}

#[test]
fn coordinates_beyond_62_bits_are_refused() {
    assert_eq!(I64_MAX, (1 << 62) - 1);
    assert_eq!(i64::COORDINATE_MIN, -I64_MAX);
    for beyond in [I64_MAX + 1, -I64_MAX - 1, i64::MAX, i64::MIN] {
        assert_eq!(
            Aabb::point([0, beyond]),
            Err(BoxError::OutOfRange { axis: 1 }),
            "{beyond}"
        );
    }
    assert_eq!(Aabb::new([0], [i64::MAX]), Err(BoxError::OutOfRange { axis: 0 }));
    assert_eq!(Aabb::new([i64::MIN], [0]), Err(BoxError::OutOfRange { axis: 0 }));
    assert!(Aabb::new([-I64_MAX; 3], [I64_MAX; 3]).is_ok());
    assert!(Aabb::new([i32::MIN; 3], [i32::MAX; 3]).is_ok());
}

#[test]
fn the_largest_distances_are_exact() {
    let (low, high) = (Aabb::point([-I64_MAX; 3]).unwrap(), Aabb::point([I64_MAX; 3]).unwrap());
    // the sum over three axes needs all but the last half bit of u128
    let side = (1_u128 << 63) - 2;
    assert_eq!(low.distance_squared(&high), 3 * side * side);
    assert_eq!(high.distance_squared(&low), 3 * side * side);

    let (low, high) = (Aabb::point([i32::MIN; 3]).unwrap(), Aabb::point([i32::MAX; 3]).unwrap());
    let side = u128::from(u32::MAX);
    assert_eq!(low.distance_squared(&high), 3 * side * side);
    assert_eq!(high.distance_squared(&low), 3 * side * side);
}

#[test]
fn boxes_that_touch_meet() {
    let bounds = Aabb::new([0, 0], [10, 10]).unwrap();
    let corner = Aabb::new([10, 10], [20, 20]).unwrap();
    let apart = Aabb::new([11, 0], [20, 10]).unwrap();
    assert!(bounds.meets(&corner) && corner.meets(&bounds));
    assert!(!bounds.meets(&apart) && !apart.meets(&bounds));
    assert_eq!(bounds.distance_squared(&corner), 0);
    assert_eq!(bounds.distance_squared(&apart), 1);
}

#[test]
fn errors_say_what_is_wrong() {
    let inverted = BoxError::Inverted { axis: 2 }.to_string();
    assert_eq!(inverted, "the lower corner is above the upper one on axis 2");
    let beyond = BoxError::OutOfRange { axis: 0 }.to_string();
    assert_eq!(beyond, "a coordinate on axis 0 is out of range");
}
