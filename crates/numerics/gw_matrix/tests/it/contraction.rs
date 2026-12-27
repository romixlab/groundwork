//! No multiplication and subtraction are contracted to one fused operation.

use core::hint::black_box;
use gw_matrix::{Envelope, MatrixError, VectorViewMut};

/// Two numbers where the rounded `a*a` is exactly `b` and the exact square is smaller, hidden from the optimiser.
fn square() -> (f64, f64) {
    let small = 1.0 / f64::from(1 << 28);
    let a = 1.0 + 3.0 * small;
    let b = 1.0 + 6.0 * small + f64::EPSILON;
    assert_eq!(a * a, b);
    (black_box(a), black_box(b))
}

#[test]
fn the_factorisation_rounds_each_product() {
    let (a, b) = square();
    let envelope = Envelope::new(&[0, 1, 3], None).unwrap();
    // the second pivot is b - a*a: zero when rounded twice, and above zero when fused
    let mut values = [1.0, a, b];
    assert_eq!(envelope.factor(&mut values), Err(MatrixError::UnusablePivot { row: 1 }));
}

#[test]
fn the_solves_round_each_product() {
    let (a, b) = square();
    let envelope = Envelope::new(&[0, 1, 3], None).unwrap();
    let factor = [1.0, a, 1.0];
    let mut x = [a, b];
    envelope.forward(&factor, &mut VectorViewMut::new(&mut x)).unwrap();
    assert_eq!(x, [a, 0.0]);
    let mut x = [b, a];
    envelope.backward(&factor, &mut VectorViewMut::new(&mut x)).unwrap();
    assert_eq!(x, [0.0, a]);
}
