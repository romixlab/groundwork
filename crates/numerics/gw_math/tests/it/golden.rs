//! The exact bits of the results. They are the same on every target, in every build profile and in every version.
//!
//! A test here that fails is never fixed by changing the expected bits of a released function.

use crate::golden_table::SINE_COSINE;
use crate::sequence::{Digest, Sequence};
use gw_math::{Mat3, Real, UnitQuaternion, Vec2, Vec3, cos, sin, sin_cos};

/// How many inputs each fixed sequence has.
const INPUTS: u32 = 1 << 20;

#[test]
fn sine_and_cosine_have_the_bits_of_the_table() {
    for &(x, sine, cosine) in SINE_COSINE {
        let x = f64::from_bits(x);
        let (s, c) = sin_cos(x);
        assert_eq!(sin(x).to_bits(), sine, "sin({x:e})");
        assert_eq!(cos(x).to_bits(), cosine, "cos({x:e})");
        assert_eq!((s.to_bits(), c.to_bits()), (sine, cosine), "sin_cos({x:e})");
    }
}

#[test]
fn what_is_not_a_finite_number_gives_one_nan() {
    const NAN: u64 = 0x7ff8_0000_0000_0000;
    let payload = f64::from_bits(0xfff8_0000_0000_1234);
    for x in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, -f64::NAN, payload] {
        let (s, c) = sin_cos(x);
        assert_eq!([sin(x), cos(x), s, c].map(f64::to_bits), [NAN; 4], "{x}");
    }
    for x in [-1.0, f64::NEG_INFINITY, -f64::NAN, payload] {
        assert_eq!(gw_math::sqrt(x).to_bits(), NAN, "{x}");
    }
}

/// The digest of sine and cosine over a sequence; the expected ones were computed with `libm` 0.2.16.
fn digest(seed: u64, draw: impl Fn(&mut Sequence) -> f64) -> u64 {
    let mut sequence = Sequence::new(seed);
    let mut digest = Digest::new();
    for _ in 0..INPUTS {
        let x = draw(&mut sequence);
        let (s, c) = (sin(x), cos(x));
        let both = sin_cos(x);
        assert_eq!(
            (both.0.to_bits(), both.1.to_bits()),
            (s.to_bits(), c.to_bits()),
            "sin_cos({x:e})"
        );
        digest.add(s.to_bits());
        digest.add(c.to_bits());
    }
    digest.value()
}

#[test]
fn digest_over_all_finite_numbers() {
    assert_eq!(digest(1, Sequence::finite), 0xdfde_7355_1128_d550);
}

#[test]
fn digest_within_8() {
    assert_eq!(digest(2, |sequence| sequence.within(3)), 0x332c_588c_b8bd_5e29);
}

#[test]
fn digest_within_a_million() {
    assert_eq!(digest(3, |sequence| sequence.within(20)), 0x5183_06ba_6294_3512);
}

#[test]
fn digest_near_quarter_turns() {
    assert_eq!(digest(4, Sequence::near_quarter_turn), 0x1cf3_eff9_d5d8_4976);
}

#[test]
fn a_turned_point_lands_on_the_same_nanometre() {
    // 420.886 mm along x, turned by 41.5 degrees: the exact x is within 10^-7 nm of half way between two nanometres.
    // Another sine or cosine that is just as good gives 315224978.
    let angle = f64::from_bits(0x3fe7_2d8f_9a83_23e6);
    let turned = 420_886_000.0 * cos(angle);
    assert_eq!(turned.to_bits(), 0x41b2_c9f3_917f_ffff);
    assert_eq!(turned.round_ties_even() as i64, 315_224_977);
    assert_eq!((420_886_000.0 * sin(angle)).round_ties_even() as i64, 278_887_502);
}

#[test]
fn square_roots_have_their_exact_bits() {
    let table: [(u64, u64); 6] = [
        (0x4000_0000_0000_0000, 0x3ff6_a09e_667f_3bcd), // 2
        (0x3fb9_9999_9999_999a, 0x3fd4_3d13_6248_490f), // 0.1
        (0x0000_0000_0000_0001, 0x1e60_0000_0000_0000), // the smallest number
        (0x7fef_ffff_ffff_ffff, 0x5fef_ffff_ffff_ffff), // the largest
        (0x8000_0000_0000_0000, 0x8000_0000_0000_0000), // -0
        (0x7ff0_0000_0000_0000, 0x7ff0_0000_0000_0000), // infinity
    ];
    for (x, root) in table {
        assert_eq!(gw_math::sqrt(f64::from_bits(x)).to_bits(), root, "{x:#x}");
    }
}

/// Every operation of the vectors, quaternions and matrices, on numbers from -8 to 8.
fn digest_of_vectors<T: Real>(number: impl Fn(f64) -> T, bits: impl Fn(T) -> u64) -> u64 {
    let mut sequence = Sequence::new(5);
    let mut digest = Digest::new();
    for _ in 0..1 << 14 {
        let mut next = || number(sequence.within(3));
        let (a, b) = (Vec2::new(next(), next()), Vec2::new(next(), next()));
        let [u, v, w] = [(); 3].map(|()| Vec3::new(next(), next(), next()));
        let factor = next();
        let p = UnitQuaternion::from_axis_angle(u, factor).expect("the axis is not zero");
        let q = UnitQuaternion::normalized(next(), next(), next(), next()).expect("the numbers are not all zero");
        for rotation in [p, q, p * q, p.inverse()] {
            assert_eq!(
                UnitQuaternion::from_parts(rotation.parts()),
                Ok(rotation),
                "a rotation can be stored"
            );
        }
        let matrix = Mat3::from_rows([u, v, w]);
        let plane = [a.normalized().expect("not zero"), (a - b) / factor];
        let space = [
            v.normalized().expect("not zero"),
            v.cross(w),
            q.rotate(v),
            matrix * v,
            (u + v) * factor - w,
        ];
        let matrices = [matrix * p.to_matrix(), matrix.inverse().expect("the rows span space")];
        let numbers = [
            a.dot(b),
            a.cross(b),
            a.length(),
            u.dot(v),
            u.length(),
            matrix.determinant(),
        ];

        numbers.into_iter().for_each(|n| digest.add(bits(n)));
        plane
            .into_iter()
            .flat_map(<[T; 2]>::from)
            .for_each(|n| digest.add(bits(n)));
        (p * q).parts().into_iter().for_each(|n| digest.add(bits(n)));
        let rows = matrices.into_iter().flat_map(|matrix| matrix.rows);
        space
            .into_iter()
            .chain(rows)
            .flat_map(<[T; 3]>::from)
            .for_each(|n| digest.add(bits(n)));
    }
    digest.value()
}

#[test]
fn digest_of_vectors_f64() {
    assert_eq!(digest_of_vectors(|x| x, f64::to_bits), 0xf68a_edd7_5e05_bf02);
}

#[test]
fn digest_of_vectors_f32() {
    assert_eq!(
        digest_of_vectors(|x| x as f32, |x| u64::from(x.to_bits())),
        0x5e72_89e0_6c37_a59c
    );
}
