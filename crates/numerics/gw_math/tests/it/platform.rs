//! Why this crate exists: `f64::sin` of the standard library does not have the same bits everywhere.
#![expect(clippy::disallowed_methods, reason = "these are the functions that are compared")]

use crate::reference::Reference;
use crate::sequence::Sequence;
use core::hint::black_box;
use gw_math::{cos, sin};

/// Compares a function with that of the standard library, prints on how many inputs they differ, and checks that
/// neither is wrong.
fn compare(name: &str, own: fn(f64) -> f64, std: fn(f64) -> f64) {
    const INPUTS: u32 = 1 << 20;
    let mut sequence = Sequence::new(21);
    let mut differ = 0;
    let mut first = None;
    for _ in 0..INPUTS {
        let x = sequence.within(3);
        if own(x).to_bits() != std(black_box(x)).to_bits() {
            differ += 1;
            first.get_or_insert(x);
        }
    }
    let target = format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS);
    let Some(x) = first else {
        println!(
            "{target}: f64::{name} has the bits of gw_math::{name} on all {INPUTS} inputs, none found that differs"
        );
        return;
    };
    println!("{target}: f64::{name} differs from gw_math::{name} on {differ} of {INPUTS} inputs, first at {x:e}");
    println!(
        "  std     {:#018x}\n  gw_math {:#018x}",
        std(x).to_bits(),
        own(x).to_bits()
    );
    let exact = Reference::new().sin_cos(x);
    let exact = if name == "sin" { exact.0 } else { exact.1 };
    assert!(exact.ulps_to(own(x)) < 1.0, "{name}({x:e}) of gw_math is off");
    assert!(
        exact.ulps_to(std(x)) < 1.0,
        "{name}({x:e}) of the standard library is off"
    );
}

#[test]
fn sine_of_the_standard_library() {
    compare("sin", sin, |x| x.sin());
}

#[test]
fn cosine_of_the_standard_library() {
    compare("cos", cos, |x| x.cos());
}
