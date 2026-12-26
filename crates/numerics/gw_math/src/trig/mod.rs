//! Sine and cosine of the `libm` crate, version 0.2.16, frozen.
//!
//! The method is that of FreeBSD's msun: take off a multiple of pi/2 ([`reduce`]), then evaluate one of two
//! polynomials on the rest, at most pi/4 in size ([`kernel`]). Every operation is one of `+ - *` in `f64` or on whole
//! numbers. Their order is what fixes the bits. **Nothing in this folder may change a result: a better version is a new
//! function with a new name.**
//!
//! What differs from `libm`, without an effect on the bits of a number:
//!
//! - An infinity or a NaN gives the NaN `0x7ff8_0000_0000_0000`, not `x - x`, whose bits depend on the processor.
//! - No operation is there only to raise a floating-point exception flag.
//! - The reduction of large arguments keeps only the precision that `f64` needs, and is cut into functions.
//! - Array elements are read with bounds checks.

// Derived from the libm crate 0.2.16, src/math/{sin,cos,sincos}.rs, whose origin is FreeBSD
// /usr/src/lib/msun/src/{s_sin,s_cos}.c. See LICENSE-LIBM.
//
// ====================================================
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//
// Developed at SunPro, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
// ====================================================

mod kernel;
mod reduce;
mod reduce_large;

use crate::nan::fixed_nan;
use kernel::{k_cos, k_sin};
use reduce::rem_pio2;

/// The upper half of the bits of pi/4, without the sign.
const PIO4_HIGH: u32 = 0x3fe9_21fb;
/// The upper half of the bits of infinity: from here on, a number is infinite or NaN.
const INFINITY_HIGH: u32 = 0x7ff0_0000;

/// The upper half of the bits of `x`, without the sign.
fn high_word(x: f64) -> u32 {
    (x.to_bits() >> 32) as u32 & 0x7fff_ffff
}

/// The sine of `x` radians.
///
/// The bits of the result are the same on every target and in every version of this crate. `sin(-0.0)` is `-0.0`. An
/// infinity or a NaN gives the NaN with the bits `0x7ff8_0000_0000_0000`.
///
/// ```
/// assert_eq!(gw_math::sin(1.0).to_bits(), 0x3fea_ed54_8f09_0cee);
/// ```
#[must_use]
pub fn sin(x: f64) -> f64 {
    let ix = high_word(x);
    if ix <= PIO4_HIGH {
        // below 2^-26 the sine rounds to x
        return if ix < 0x3e50_0000 { x } else { k_sin(x, 0.0, false) };
    }
    if ix >= INFINITY_HIGH {
        return fixed_nan();
    }
    let (n, y0, y1) = rem_pio2(x);
    match n & 3 {
        0 => k_sin(y0, y1, true),
        1 => k_cos(y0, y1),
        2 => -k_sin(y0, y1, true),
        _ => -k_cos(y0, y1),
    }
}

/// The cosine of `x` radians.
///
/// The bits of the result are the same on every target and in every version of this crate. An infinity or a NaN gives
/// the NaN with the bits `0x7ff8_0000_0000_0000`.
///
/// ```
/// assert_eq!(gw_math::cos(1.0).to_bits(), 0x3fe1_4a28_0fb5_068c);
/// ```
#[must_use]
pub fn cos(x: f64) -> f64 {
    let ix = high_word(x);
    if ix <= PIO4_HIGH {
        // below 2^-27 * sqrt(2) the cosine rounds to one
        return if ix < 0x3e46_a09e { 1.0 } else { k_cos(x, 0.0) };
    }
    if ix >= INFINITY_HIGH {
        return fixed_nan();
    }
    let (n, y0, y1) = rem_pio2(x);
    match n & 3 {
        0 => k_cos(y0, y1),
        1 => -k_sin(y0, y1, true),
        2 => -k_cos(y0, y1),
        _ => k_sin(y0, y1, true),
    }
}

/// The sine and the cosine of `x` radians, in this order.
///
/// The bits are those of [`sin`] and [`cos`], for the work of little more than one of them.
///
/// ```
/// let (sine, cosine) = gw_math::sin_cos(2.5);
/// assert_eq!(sine.to_bits(), gw_math::sin(2.5).to_bits());
/// assert_eq!(cosine.to_bits(), gw_math::cos(2.5).to_bits());
/// ```
#[must_use]
pub fn sin_cos(x: f64) -> (f64, f64) {
    let ix = high_word(x);
    if ix <= PIO4_HIGH {
        // below 2^-27 * sqrt(2)
        return if ix < 0x3e46_a09e {
            (x, 1.0)
        } else {
            (k_sin(x, 0.0, false), k_cos(x, 0.0))
        };
    }
    if ix >= INFINITY_HIGH {
        return (fixed_nan(), fixed_nan());
    }
    let (n, y0, y1) = rem_pio2(x);
    let (s, c) = (k_sin(y0, y1, true), k_cos(y0, y1));
    match n & 3 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}
