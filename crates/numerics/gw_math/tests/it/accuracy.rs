//! How far sine and cosine are from the exact value, in units of the last place (ulp).

use crate::reference::Reference;
use crate::sequence::Sequence;
use gw_math::sin_cos;

/// The number of inputs per range when `GW_MATH_SAMPLES` does not say another (`just accuracy`).
const SAMPLES: u32 = 4_000;

struct Worst {
    error: f64,
    at: f64,
}

impl Worst {
    fn see(&mut self, error: f64, at: f64) {
        if error > self.error {
            *self = Self { error, at };
        }
    }
}

/// Measures one range, prints the largest errors and holds them below 0.85 ulp.
fn measure(range: &str, seed: u64, draw: impl Fn(&mut Sequence) -> f64) {
    let samples = std::env::var("GW_MATH_SAMPLES").map_or(SAMPLES, |n| n.parse().expect("a number of samples"));
    let reference = Reference::new();
    let mut sequence = Sequence::new(seed);
    let (mut sine, mut cosine) = (Worst { error: 0.0, at: 0.0 }, Worst { error: 0.0, at: 0.0 });
    for _ in 0..samples {
        let x = draw(&mut sequence);
        // the reference has too few bits for the sine of smaller numbers, which is x
        if x.abs() < 1e-30 {
            continue;
        }
        let (s, c) = sin_cos(x);
        let exact = reference.sin_cos(x);
        sine.see(exact.0.ulps_to(s), x);
        cosine.see(exact.1.ulps_to(c), x);
    }
    println!("{range}, {samples} inputs:");
    println!(
        "  sin at most {:.4} ulp, at {:e} ({:#x})",
        sine.error,
        sine.at,
        sine.at.to_bits()
    );
    println!(
        "  cos at most {:.4} ulp, at {:e} ({:#x})",
        cosine.error,
        cosine.at,
        cosine.at.to_bits()
    );
    assert!(
        sine.error < 0.85,
        "the sine is off by {} ulp at {:e}",
        sine.error,
        sine.at
    );
    assert!(
        cosine.error < 0.85,
        "the cosine is off by {} ulp at {:e}",
        cosine.error,
        cosine.at
    );
}

#[test]
fn within_an_eighth_of_a_turn() {
    measure("-pi/4 to pi/4", 11, |sequence| {
        sequence.within(0) * core::f64::consts::FRAC_PI_4
    });
}

#[test]
fn within_8() {
    measure("-8 to 8", 12, |sequence| sequence.within(3));
}

#[test]
fn within_a_million() {
    measure("-2^20 to 2^20", 13, |sequence| sequence.within(20));
}

#[test]
fn near_quarter_turns() {
    measure(
        "within 8 ulp of a multiple of pi/2, up to 2^20 of them",
        14,
        Sequence::near_quarter_turn,
    );
}

#[test]
fn all_finite_numbers() {
    measure("all exponents from 1e-30 up", 15, Sequence::finite);
}
