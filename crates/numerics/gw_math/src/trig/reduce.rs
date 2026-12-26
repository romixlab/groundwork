//! What is left of an argument when multiples of pi/2 are taken off.

// Derived from the libm crate 0.2.16, src/math/rem_pio2.rs, whose origin is FreeBSD
// /usr/src/lib/msun/src/e_rem_pio2.c. See LICENSE-LIBM.
//
// ====================================================
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//
// Developed at SunPro, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
// ====================================================
//
// Optimized by Bruce D. Evans.

use super::high_word;
use super::reduce_large::{TWO_POW_24, rem_pio2_large};

/// Added and taken off again, it rounds a number to a whole one: 1.5 * 2^52.
const TO_INT: f64 = f64::from_bits(0x4338_0000_0000_0000);
/// The first 53 bits of 2/pi.
const INV_PIO2: f64 = f64::from_bits(0x3fe4_5f30_6dc9_c883); // 6.36619772367581382433e-01
/// The first 33 bits of pi/2.
const PIO2_1: f64 = f64::from_bits(0x3ff9_21fb_5440_0000); // 1.57079632673412561417e+00
/// pi/2 - `PIO2_1`
const PIO2_1T: f64 = f64::from_bits(0x3dd0_b461_1a62_6331); // 6.07710050650619224932e-11
/// The second 33 bits of pi/2.
const PIO2_2: f64 = f64::from_bits(0x3dd0_b461_1a60_0000); // 6.07710050630396597660e-11
/// pi/2 - (`PIO2_1` + `PIO2_2`)
const PIO2_2T: f64 = f64::from_bits(0x3ba3_198a_2e03_7073); // 2.02226624879595063154e-21
/// The third 33 bits of pi/2.
const PIO2_3: f64 = f64::from_bits(0x3ba3_198a_2e00_0000); // 2.02226624871116645580e-21
/// pi/2 - (`PIO2_1` + `PIO2_2` + `PIO2_3`)
const PIO2_3T: f64 = f64::from_bits(0x397b_839a_2520_49c1); // 8.47842766036889956997e-32

/// The number of quarter turns in a finite `x` of more than pi/4, and the rest as a number and its tail.
///
/// Only the last two bits of the number of quarter turns are right.
pub(super) fn rem_pio2(x: f64) -> (i32, f64, f64) {
    let ix = high_word(x);
    if ix <= 0x401c_463b && !near_multiple(ix) {
        // up to 9pi/4
        let turns = match ix {
            ..=0x4002_d97c => 1, // 3pi/4
            ..=0x400f_6a7a => 2, // 5pi/4
            ..=0x4015_fdbc => 3, // 7pi/4
            _ => 4,
        };
        return take_off(x, turns);
    }
    if ix < 0x4139_21fb {
        // up to 2^20 * pi/2
        return medium(x, ix);
    }
    large(x, ix)
}

/// One of the first four multiples of pi/2 is so close that more of its bits are needed.
fn near_multiple(ix: u32) -> bool {
    (ix <= 0x400f_6a7a && ix & 0xf_ffff == 0x9_21fb) || ix == 0x4012_d97c || ix == 0x4019_21fb
}

/// Takes one to four quarter turns off, in one round that is good to 85 bits.
fn take_off(x: f64, turns: i32) -> (i32, f64, f64) {
    let multiple = f64::from(turns);
    if x > 0.0 {
        let z = x - multiple * PIO2_1;
        let y0 = z - multiple * PIO2_1T;
        (turns, y0, (z - y0) - multiple * PIO2_1T)
    } else {
        let z = x + multiple * PIO2_1;
        let y0 = z + multiple * PIO2_1T;
        (-turns, y0, (z - y0) + multiple * PIO2_1T)
    }
}

/// Takes up to 2^20 quarter turns off, in up to three rounds.
fn medium(x: f64, ix: u32) -> (i32, f64, f64) {
    let exponent = |y: f64| (y.to_bits() >> 52) as i32 & 0x7ff;
    let f_n = (x * INV_PIO2 + TO_INT) - TO_INT;
    let mut r = x - f_n * PIO2_1;
    let mut w = f_n * PIO2_1T; // first round, good to 85 bits
    let mut y0 = r - w;
    let ex = (ix >> 20) as i32;
    if ex - exponent(y0) > 16 {
        let t = r; // second round, good to 118 bits
        w = f_n * PIO2_2;
        r = t - w;
        w = f_n * PIO2_2T - ((t - r) - w);
        y0 = r - w;
        if ex - exponent(y0) > 49 {
            let t = r; // third round, good to 151 bits, which covers all cases
            w = f_n * PIO2_3;
            r = t - w;
            w = f_n * PIO2_3T - ((t - r) - w);
            y0 = r - w;
        }
    }
    (f_n as i32, y0, (r - y0) - w)
}

/// Takes any number of quarter turns off, with as many bits of 2/pi as the argument needs.
fn large(x: f64, ix: u32) -> (i32, f64, f64) {
    // |x| = z * 2^(exponent - 23) with z in 2^23..2^24, cut into three whole numbers of 24 bits
    let mut z = f64::from_bits((x.to_bits() & (!1 >> 12)) | ((0x3ff + 23) << 52));
    let mut tx = [0.0; 3];
    for part in &mut tx[..2] {
        *part = f64::from(z as i32);
        z = (z - *part) * TWO_POW_24;
    }
    tx[2] = z;
    // the first part is never zero
    let used = tx.iter().rposition(|&part| part != 0.0).map_or(1, |last| last + 1);
    let (n, y0, y1) = rem_pio2_large(&tx[..used], (ix >> 20) as i32 - (0x3ff + 23));
    if x < 0.0 { (-n, -y0, -y1) } else { (n, y0, y1) }
}
