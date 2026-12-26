//! The square root, correctly rounded.
//!
//! IEEE 754 fixes every bit of a square root, so the processor's instruction and the integer version give the same
//! result. `core` has no stable square root, and `std` is not available here. The instruction is used on x86-64 and
//! aarch64; all other targets, WebAssembly among them, use whole numbers, which are slower.

use crate::nan::fixed_nan;

/// The square root of `x`, correctly rounded.
///
/// `sqrt(-0.0)` is `-0.0`. A NaN or a number below zero gives the NaN with the bits
/// `0x7ff8_0000_0000_0000`, on every target.
#[must_use]
pub fn sqrt(x: f64) -> f64 {
    if x >= 0.0 { root(x) } else { fixed_nan() }
}

#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
#[expect(unsafe_code, reason = "core offers the square root instruction only as an intrinsic")]
fn root(x: f64) -> f64 {
    use core::arch::x86_64::{_mm_cvtsd_f64, _mm_set_sd, _mm_sqrt_sd};
    // SAFETY: the intrinsics need SSE2, which the cfg of this function says the whole build has.
    unsafe {
        let x = _mm_set_sd(x);
        _mm_cvtsd_f64(_mm_sqrt_sd(x, x))
    }
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[expect(unsafe_code, reason = "core offers the square root instruction only as an intrinsic")]
fn root(x: f64) -> f64 {
    use core::arch::aarch64::{vdup_n_f64, vget_lane_f64, vsqrt_f64};
    // SAFETY: the intrinsics need NEON, which the cfg of this function says the whole build has.
    unsafe { vget_lane_f64::<0>(vsqrt_f64(vdup_n_f64(x))) }
}

#[cfg(not(any(
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "aarch64", target_feature = "neon")
)))]
use integer_root as root;

/// The square root of a number that is not below zero, in whole numbers.
#[cfg(any(
    test,
    not(any(
        all(target_arch = "x86_64", target_feature = "sse2"),
        all(target_arch = "aarch64", target_feature = "neon")
    ))
))]
fn integer_root(x: f64) -> f64 {
    const FRACTION_BITS: u32 = 52;
    const IMPLICIT_ONE: u64 = 1 << FRACTION_BITS;
    if x == 0.0 || x == f64::INFINITY {
        return x;
    }
    // x = mantissa * 2^exponent, with the mantissa in 2^52..2^53
    let fraction = x.to_bits() & (IMPLICIT_ONE - 1);
    let biased = (x.to_bits() >> FRACTION_BITS) as i32;
    let (mut mantissa, mut exponent) = if biased == 0 {
        let shift = fraction.leading_zeros() - (63 - FRACTION_BITS);
        (fraction << shift, -1074 - shift as i32)
    } else {
        (fraction | IMPLICIT_ONE, biased - 1075)
    };
    if exponent % 2 != 0 {
        mantissa <<= 1;
        exponent -= 1;
    }
    // The root of mantissa * 2^56 has 55 bits: the 53 of the result, then two that decide the rounding. A root is
    // never half way between two numbers, so what is cut off below them does not matter.
    let root = (u128::from(mantissa) << 56).isqrt() as u64;
    let rounded = (root >> 2) + ((root >> 1) & 1);
    // the result is rounded * 2^(exponent / 2 - 26), and a carry out of the fraction raises the exponent as it should
    let biased = (exponent / 2 - 26 + 1075) as u64;
    f64::from_bits((biased << FRACTION_BITS) + (rounded - IMPLICIT_ONE))
}

#[cfg(test)]
mod tests {
    use super::{integer_root, sqrt};

    #[test]
    fn the_instruction_and_the_whole_numbers_agree() {
        let special = [
            0.0,
            -0.0,
            1.0,
            2.0,
            4.0,
            f64::MIN_POSITIVE,
            f64::MAX,
            f64::INFINITY,
            5e-324,
            1.5e-323,
        ];
        for x in special {
            assert_eq!(integer_root(x).to_bits(), sqrt(x).to_bits(), "{x:e}");
        }
        let mut bits = 0x9e37_79b9_7f4a_7c15_u64;
        for _ in 0..200_000 {
            bits = bits.wrapping_mul(0xd134_2543_de82_ef95).wrapping_add(1);
            let any = f64::from_bits((bits >> 1).min(f64::MAX.to_bits()));
            let subnormal = f64::from_bits(bits >> 12);
            // a square and its neighbours are the closest a root comes to a tie
            let square = f64::from(bits as u32) * f64::from(bits as u32);
            for x in [any, subnormal, square, square.next_up(), square.next_down().max(0.0)] {
                assert_eq!(integer_root(x).to_bits(), sqrt(x).to_bits(), "{x:e}");
            }
        }
    }
}
