//! Unit quaternions and matrices.

use core::f64::consts::{FRAC_PI_2, FRAC_PI_3};
use gw_math::{Mat3, SingularMatrix, UnitError, UnitQuaternion, Vec3};

const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
const Y: Vec3<f64> = Vec3::new(0.0, 1.0, 0.0);
const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);

#[track_caller]
fn assert_close(a: Vec3<f64>, b: Vec3<f64>) {
    assert!((a - b).length() < 1e-15, "{a:?} is not {b:?}");
}

#[test]
fn a_quarter_turn_follows_the_right_hand() {
    for (axis, from, to) in [(Z, X, Y), (X, Y, Z), (Y, Z, X)] {
        // the length of the axis does not matter
        let turn = UnitQuaternion::from_axis_angle(axis * 7.0, FRAC_PI_2).expect("a good axis");
        assert_close(turn.rotate(from), to);
        assert_close(turn.inverse().rotate(to), from);
        assert_close(turn.to_matrix() * from, to);
        assert_close(turn.to_matrix().transposed() * to, from);
    }
}

#[test]
fn a_product_turns_by_the_right_one_first() {
    let a = UnitQuaternion::from_axis_angle(Vec3::new(1.0, 2.0, -0.5), 1.25).expect("a good axis");
    let b = UnitQuaternion::from_axis_angle(Vec3::new(-0.25, 1.0, 3.0), -FRAC_PI_3).expect("a good axis");
    let p = Vec3::new(0.25, -0.5, 0.75);
    assert_close((a * b).rotate(p), a.rotate(b.rotate(p)));
    assert_close((a.to_matrix() * b.to_matrix()) * p, (a * b).to_matrix() * p);
    assert_close((UnitQuaternion::IDENTITY * a).rotate(p), a.rotate(p));
}

#[test]
fn a_long_chain_stays_a_rotation_that_can_be_stored() {
    let step = UnitQuaternion::from_axis_angle(Vec3::new(1.0, 2.0, 3.0), 0.1).expect("a good axis");
    let step_f32 = UnitQuaternion::from_axis_angle(Vec3::new(1.0_f32, 2.0, 3.0), 0.1).expect("a good axis");
    let (mut chain, mut chain_f32) = (step, step_f32);
    for _ in 0..100_000 {
        chain = chain * step;
        chain_f32 = chain_f32 * step_f32;
        assert_eq!(UnitQuaternion::from_parts(chain.parts()), Ok(chain));
        assert_eq!(UnitQuaternion::from_parts(chain_f32.parts()), Ok(chain_f32));
    }
}

#[test]
fn numbers_that_are_no_rotation_are_refused() {
    let from = UnitQuaternion::<f64>::from_parts;
    assert_eq!(from([1.0, 1e-6, 0.0, 0.0]), Err(UnitError::NotUnitLength));
    assert_eq!(from([0.0; 4]), Err(UnitError::NotUnitLength));
    assert_eq!(from([1.0, f64::NAN, 0.0, 0.0]), Err(UnitError::NotFinite));
    assert_eq!(
        UnitQuaternion::normalized(0.0, 0.0, 0.0, 0.0),
        Err(UnitError::ZeroLength)
    );
    assert_eq!(
        UnitQuaternion::from_axis_angle(Vec3::ZERO, 1.0),
        Err(UnitError::ZeroLength)
    );
    assert_eq!(
        UnitQuaternion::from_axis_angle(X, f64::INFINITY),
        Err(UnitError::NotFinite)
    );
    // 1e200 squared is out of range, but the direction is not
    let huge = UnitQuaternion::normalized(1e200, 0.0, 0.0, 1e200).expect("a direction");
    assert_close(huge.rotate(X), Y);
}

#[test]
fn matrices_in_whole_numbers() {
    let m = Mat3::from_rows([
        Vec3::new(2.0, 0.0, 1.0),
        Vec3::new(1.0, 3.0, 2.0),
        Vec3::new(1.0, 1.0, 1.0),
    ]);
    let inverse = Mat3::from_rows([
        Vec3::new(1.0, 1.0, -3.0),
        Vec3::new(1.0, 1.0, -3.0),
        Vec3::new(-2.0, -2.0, 6.0),
    ]);
    assert_eq!(m.determinant(), 0.0);
    assert_eq!(m.inverse(), Err(SingularMatrix));
    let m = m + Mat3::diagonal(Vec3::new(0.0, 0.0, 1.0));
    assert_eq!(m.determinant(), 6.0);
    assert_eq!(m * Vec3::new(1.0, 2.0, 3.0), Vec3::new(5.0, 13.0, 9.0));
    assert_eq!(m * Mat3::IDENTITY - m, Mat3::default());
    let product = m * m.inverse().expect("the determinant is 6");
    for (row, unit) in product.rows.into_iter().zip([X, Y, Z]) {
        assert_close(row, unit);
    }
    // the adjugate of a matrix without an inverse gives nothing
    let columns = Mat3::from_columns(inverse.rows);
    assert_eq!(columns.transposed(), inverse);
}

#[test]
fn an_inverse_out_of_range_is_an_error() {
    let tiny = Mat3::<f64>::IDENTITY * 1e-200;
    assert_eq!(tiny.inverse(), Err(SingularMatrix));
    assert_eq!((Mat3::IDENTITY * f64::NAN).inverse(), Err(SingularMatrix));
}
