//! The reduction of large arguments, with the digits of 2/pi.

// Derived from the libm crate 0.2.16, src/math/rem_pio2_large.rs, whose origin is FreeBSD
// /usr/src/lib/msun/src/k_rem_pio2.c. See LICENSE-LIBM.
//
// ====================================================
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//
// Developed at SunSoft, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
// ====================================================

pub(super) const TWO_POW_24: f64 = f64::from_bits(0x4170_0000_0000_0000);
const TWO_POW_MINUS_24: f64 = f64::from_bits(0x3e70_0000_0000_0000);

/// The first digits of 2/pi that are used, less one; more follow only where these cancel out.
const JK: usize = 4;
/// Room for the digits: the first `JK + 1`, and those that follow.
const DIGITS: usize = 20;

/// The digits of 2/pi after the point, in base 2^24.
///
/// An `f64` needs at most 50 of them.
const IPIO2: [i32; 66] = [
    0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62, 0x95993C, 0x439041, 0xFE5163, 0xABDEBB, 0xC561B7,
    0x246E3A, 0x424DD2, 0xE00649, 0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129, 0xA73EE8, 0x8235F5, 0x2EBB44, 0x84E99C,
    0x7026B4, 0x5F7E41, 0x3991D6, 0x398353, 0x39F49C, 0x845F8B, 0xBDF928, 0x3B1FF8, 0x97FFDE, 0x05980F, 0xEF2F11,
    0x8B5A0A, 0x6D1F6D, 0x367ECF, 0x27CB09, 0xB74F46, 0x3F669E, 0x5FEA2D, 0x7527BA, 0xC7EBE5, 0xF17B3D, 0x0739F7,
    0x8A5292, 0xEA6BFB, 0x5FB11F, 0x8D5D08, 0x560330, 0x46FC7B, 0x6BABF0, 0xCFBC20, 0x9AF436, 0x1DA9E3, 0x91615E,
    0xE61B08, 0x659985, 0x5F14A0, 0x68408D, 0xFFD880, 0x4D7327, 0x310606, 0x1556CA, 0x73A8C9, 0x60E27B, 0xC08C6B,
];

/// pi/2 cut into numbers of 24 bits.
const PIO2: [f64; JK + 1] = [
    f64::from_bits(0x3ff9_21fb_4000_0000), // 1.57079625129699707031e+00
    f64::from_bits(0x3e74_442d_0000_0000), // 7.54978941586159635335e-08
    f64::from_bits(0x3cf8_4698_8000_0000), // 5.39030252995776476554e-15
    f64::from_bits(0x3b78_cc51_6000_0000), // 3.28200341580791294123e-22
    f64::from_bits(0x39f0_1b83_8000_0000), // 1.27065575308067607349e-29
];

/// 2^n, for the exponents of normal numbers.
fn two_pow(n: i32) -> f64 {
    debug_assert!(n > -1023, "2^{n} is below the normal numbers");
    debug_assert!(n < 1024, "2^{n} is above the normal numbers");
    f64::from_bits(((1023 + n) as u64) << 52)
}

/// The number of quarter turns in `x`, modulo 8, and the rest as a number and its tail.
///
/// `x` holds one to three whole numbers of 24 bits, the first not zero. The argument is
/// `(x[0] + x[1]*2^-24 + x[2]*2^-48) * 2^e0`.
///
/// It multiplies `x` by the digits of 2/pi that matter. Those before them give a multiple of 8 turns, those after them
/// are too small. The fraction of the product, times pi/2, is the rest. The work does not grow with the argument.
pub(super) fn rem_pio2_large(x: &[f64], e0: i32) -> (i32, f64, f64) {
    let jx = x.len() - 1;
    let jv = ((e0 - 3) / 24).max(0);
    // the exponent of q[0]; at most 2
    let mut q0 = e0 - 24 * (jv + 1);
    let jv = jv as usize;

    // the digits of 2/pi that meet the digits of x, with zeros before the first
    let mut f = [0.0; DIGITS];
    for (i, digit) in f.iter_mut().enumerate().take(jx + JK + 1) {
        *digit = if jv + i < jx {
            0.0
        } else {
            f64::from(IPIO2[jv + i - jx])
        };
    }
    // the product, digit by digit, before any carry
    let mut q = [0.0; DIGITS];
    for i in 0..=JK {
        q[i] = product_digit(x, &f, i);
    }

    let mut iq = [0; DIGITS];
    let mut jz = JK;
    let (n, mut z, half) = loop {
        let z = carry_digits(&q, &mut iq, jz);
        let (n, z, half) = split_turns(z, q0, &mut iq[..jz]);
        if z != 0.0 || iq[JK..jz].iter().any(|&digit| digit != 0) {
            break (n, z, half);
        }
        // every bit cancelled out: take as many digits more as there are zeros
        let more = 1 + iq[..JK].iter().rev().take_while(|&&digit| digit == 0).count();
        for i in jz + 1..=jz + more {
            f[jx + i] = f64::from(IPIO2[jv + i]);
            q[i] = product_digit(x, &f, i);
        }
        jz += more;
    };

    // the last digits: zeros are dropped, a remainder becomes one or two digits
    if z == 0.0 {
        loop {
            jz -= 1;
            q0 -= 24;
            if iq[jz] != 0 {
                break;
            }
        }
    } else {
        z *= two_pow(-q0);
        if z >= TWO_POW_24 {
            let upper = f64::from((TWO_POW_MINUS_24 * z) as i32);
            iq[jz] = (z - TWO_POW_24 * upper) as i32;
            jz += 1;
            q0 += 24;
            iq[jz] = upper as i32;
        } else {
            iq[jz] = z as i32;
        }
    }

    let (y0, y1) = times_pio2(&iq[..=jz], q0);
    if half { (n & 7, -y0, -y1) } else { (n & 7, y0, y1) }
}

/// One digit of the product of `x` and the digits of 2/pi.
fn product_digit(x: &[f64], f: &[f64; DIGITS], i: usize) -> f64 {
    let last = x.len() - 1 + i;
    x.iter()
        .enumerate()
        .fold(0.0, |sum, (j, part)| sum + part * f[last - j])
}

/// Carries from the last digit to the first; returns the first, with what was carried into it.
///
/// The other digits go into `iq`, the last one first.
fn carry_digits(q: &[f64; DIGITS], iq: &mut [i32; DIGITS], jz: usize) -> f64 {
    let mut z = q[jz];
    for (i, j) in (1..=jz).rev().enumerate() {
        let carry = f64::from((TWO_POW_MINUS_24 * z) as i32);
        iq[i] = (z - TWO_POW_24 * carry) as i32;
        z = q[j - 1] + carry;
    }
    z
}

/// Splits the product into whole quarter turns, rounded to the nearest, and the fraction.
///
/// Returns the turns, what is left of the first digit, and whether the turns were rounded up; `iq` then holds one less
/// the fraction.
fn split_turns(z: f64, q0: i32, iq: &mut [i32]) -> (i32, f64, bool) {
    let last = iq.len() - 1;
    let mut z = z * two_pow(q0);
    // whole multiples of 8 turns go; z is not negative and below 2^53
    z -= 8.0 * (z * 0.125) as i64 as f64;
    let mut n = z as i32;
    z -= f64::from(n);
    let mut half = z >= 0.5;
    if q0 > 0 {
        // the first bits of the next digit belong to the turns
        let turns = iq[last] >> (24 - q0);
        n += turns;
        iq[last] -= turns << (24 - q0);
        half = iq[last] >> (23 - q0) > 0;
    } else if q0 == 0 {
        half = iq[last] >> 23 > 0;
    }
    if !half {
        return (n, z, false);
    }
    let borrowed = complement(iq);
    if q0 > 0 {
        iq[last] &= (1 << (24 - q0)) - 1;
    }
    // with q0 >= 0 the first digit has no fraction, and z is zero
    if q0 < 0 {
        z = 1.0 - z;
        if borrowed {
            z -= two_pow(q0);
        }
    }
    (n + 1, z, true)
}

/// Replaces the digits by one less their value, from the last digit (`iq[0]`) on; false when all are zero.
fn complement(iq: &mut [i32]) -> bool {
    let mut borrowed = false;
    for digit in iq {
        if borrowed {
            *digit = 0xff_ffff - *digit;
        } else if *digit != 0 {
            borrowed = true;
            *digit = 0x100_0000 - *digit;
        }
    }
    borrowed
}

/// The fraction in `iq`, whose first digit has the exponent `q0`, times pi/2: a number and its tail.
fn times_pio2(iq: &[i32], q0: i32) -> (f64, f64) {
    let jz = iq.len() - 1;
    let mut q = [0.0; DIGITS];
    let mut scale = two_pow(q0);
    for (part, &digit) in q.iter_mut().zip(iq).rev() {
        *part = scale * f64::from(digit);
        scale *= TWO_POW_MINUS_24;
    }
    // the product, the largest part first
    let mut fq = [0.0; DIGITS];
    for i in (0..=jz).rev() {
        fq[jz - i] = PIO2
            .iter()
            .zip(&q[i..=jz])
            .fold(0.0, |sum, (part, digit)| sum + part * digit);
    }
    let fq = &fq[..=jz];
    let y0 = fq.iter().rev().fold(0.0, |sum, part| sum + part);
    let y1 = fq[1..].iter().fold(fq[0] - y0, |sum, part| sum + part);
    (y0, y1)
}
