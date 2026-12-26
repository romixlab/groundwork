//! Sine and cosine to about 200 bits, in whole numbers only: what the accuracy is measured against.

/// A number from 0 up, in steps of 2^-256; the lowest 64 bits come first.
type Fixed = [u64; 5];

const FRACTION_BITS: i32 = 256;
const ONE: Fixed = [0, 0, 0, 0, 1];
/// 64-bit words of 2/pi: the largest `f64` skips the first 971 bits, and 384 more are read.
const WORDS: usize = 24;

/// Pi and 2/pi, computed once.
pub(crate) struct Reference {
    half_pi: Fixed,
    /// The bits of 2/pi after the point, the first word first.
    two_over_pi: [u64; WORDS],
}

/// A result with its sign.
pub(crate) struct Exact {
    negative: bool,
    size: Fixed,
}

impl Reference {
    pub(crate) fn new() -> Self {
        let pi = pi();
        // 2/pi, bit by bit: the remainder is doubled, and pi taken off where it fits
        let mut rest = [0; WORDS];
        rest[WORDS - 1] = 2;
        let mut two_over_pi = [0; WORDS];
        for bit in 0..64 * WORDS {
            rest = add(rest, rest);
            if rest.iter().rev().ge(pi.iter().rev()) {
                rest = subtract(rest, pi);
                two_over_pi[bit / 64] |= 1 << (63 - bit % 64);
            }
        }
        let mut half_pi = [0; 5];
        half_pi.copy_from_slice(&pi[WORDS - 5..]);
        Self {
            half_pi: divide(half_pi, 2),
            two_over_pi,
        }
    }

    /// The sine and the cosine of a finite number.
    pub(crate) fn sin_cos(&self, x: f64) -> (Exact, Exact) {
        let (mantissa, exponent) = parts(x);
        // x * 2/pi modulo 2^64, with 320 bits after the point: the bits before these are multiples of 2^64
        let mut turns = [0; 6];
        let mut carry = 0;
        for (i, word) in turns.iter_mut().enumerate() {
            let digit = self.bits_from(exponent - 64 + 64 * (5 - i as i32));
            let product = u128::from(digit) * u128::from(mantissa) + carry;
            *word = product as u64;
            carry = product >> 64;
        }
        let [_, a, b, c, d, whole] = turns;
        let mut fraction = [a, b, c, d, 0];
        let up = d >> 63 == 1;
        if up {
            fraction = subtract(ONE, fraction);
        }
        let quarter = (whole + u64::from(up)) % 4;
        let rest = multiply(fraction, self.half_pi);

        let sine = Exact {
            negative: up ^ (quarter >= 2),
            size: series(rest, rest, 1),
        };
        let cosine = Exact {
            negative: quarter == 1 || quarter == 2,
            size: series(ONE, rest, 0),
        };
        let (mut sine, cosine) = if quarter % 2 == 0 {
            (sine, cosine)
        } else {
            // sin(r + pi/2) = cos(r), cos(r + pi/2) = -sin(r)
            let turned = Exact {
                negative: up ^ (quarter == 1),
                size: sine.size,
            };
            (
                Exact {
                    negative: quarter == 3,
                    size: cosine.size,
                },
                turned,
            )
        };
        sine.negative ^= x < 0.0;
        (sine, cosine)
    }

    /// 64 bits of 2/pi from the one with the weight 2^-(first + 1) on; zeros stand before the point.
    fn bits_from(&self, first: i32) -> u64 {
        let word = |n: i32| usize::try_from(n).map_or(0, |n| self.two_over_pi[n]);
        let (n, shift) = (first.div_euclid(64), first.rem_euclid(64));
        let pair = u128::from(word(n)) << 64 | u128::from(word(n + 1));
        (pair >> (64 - shift)) as u64
    }
}

impl Exact {
    /// How far `computed` is from this number, in units of the last place of an `f64` of this size.
    pub(crate) fn ulps_to(&self, computed: f64) -> f64 {
        assert_eq!(computed.is_sign_negative(), self.negative, "the sign of {computed:e}");
        let (mantissa, exponent) = parts(computed);
        let shift = FRACTION_BITS + exponent;
        assert!(shift >= 0, "{computed:e} is too small for this reference");
        let mut fixed = [0; 5];
        let word = shift as usize / 64;
        let wide = u128::from(mantissa) << (shift % 64);
        fixed[word] = wide as u64;
        if wide >> 64 != 0 {
            fixed[word + 1] = (wide >> 64) as u64;
        }
        let apart = if fixed.iter().rev().ge(self.size.iter().rev()) {
            subtract(fixed, self.size)
        } else {
            subtract(self.size, fixed)
        };
        let top = self
            .size
            .iter()
            .rposition(|&word| word != 0)
            .expect("no sine of an f64 but that of 0 is 0");
        let leading = top as i32 * 64 + self.size[top].ilog2() as i32;
        apart
            .iter()
            .zip(0..)
            .map(|(&word, i)| word as f64 * two_pow(64 * i + 52 - leading))
            .sum()
    }
}

/// The mantissa and the exponent of a finite number without its sign.
fn parts(x: f64) -> (u64, i32) {
    let fraction = x.to_bits() & ((1 << 52) - 1);
    match (x.to_bits() >> 52) as i32 & 0x7ff {
        0 => (fraction, -1074),
        biased => (fraction | 1 << 52, biased - 1075),
    }
}

fn two_pow(n: i32) -> f64 {
    f64::from_bits(((1023 + n) as u64) << 52)
}

/// `first - first*x^2/(k+1)(k+2) + ...`, until the terms are zero.
fn series(first: Fixed, x: Fixed, k: u64) -> Fixed {
    let square = multiply(x, x);
    let (mut sum, mut term, mut k) = (first, first, k);
    while term != [0; 5] {
        term = divide(multiply(term, square), (k + 1) * (k + 2));
        sum = if k / 2 % 2 == 0 {
            subtract(sum, term)
        } else {
            add(sum, term)
        };
        k += 2;
    }
    sum
}

/// Pi by Machin's formula, `16 atan(1/5) - 4 atan(1/239)`; the last word is the whole part.
fn pi() -> [u64; WORDS] {
    let arctangent = |scale: u64, n: u64| {
        let mut power = [0; WORDS];
        power[WORDS - 1] = scale;
        power = divide(power, n);
        let mut sum = power;
        for k in 1.. {
            power = divide(power, n * n);
            let term = divide(power, 2 * k + 1);
            if term == [0; WORDS] {
                break;
            }
            sum = if k % 2 == 1 {
                subtract(sum, term)
            } else {
                add(sum, term)
            };
        }
        sum
    };
    subtract(arctangent(16, 5), arctangent(4, 239))
}

fn add<const N: usize>(mut a: [u64; N], b: [u64; N]) -> [u64; N] {
    let mut carry = false;
    for (a, b) in a.iter_mut().zip(b) {
        let (sum, first) = a.overflowing_add(b);
        let (sum, second) = sum.overflowing_add(u64::from(carry));
        (*a, carry) = (sum, first | second);
    }
    a
}

fn subtract<const N: usize>(mut a: [u64; N], b: [u64; N]) -> [u64; N] {
    let mut borrow = false;
    for (a, b) in a.iter_mut().zip(b) {
        let (rest, first) = a.overflowing_sub(b);
        let (rest, second) = rest.overflowing_sub(u64::from(borrow));
        (*a, borrow) = (rest, first | second);
    }
    assert!(!borrow, "a difference below zero");
    a
}

fn divide<const N: usize>(mut a: [u64; N], divisor: u64) -> [u64; N] {
    let mut rest = 0;
    for word in a.iter_mut().rev() {
        let value = rest << 64 | u128::from(*word);
        *word = (value / u128::from(divisor)) as u64;
        rest = value % u128::from(divisor);
    }
    a
}

fn multiply(a: Fixed, b: Fixed) -> Fixed {
    let mut product = [0; 10];
    for (i, &a) in a.iter().enumerate() {
        let mut carry = 0;
        for (j, &b) in b.iter().enumerate() {
            let sum = u128::from(a) * u128::from(b) + u128::from(product[i + j]) + carry;
            product[i + j] = sum as u64;
            carry = sum >> 64;
        }
        product[i + 5] = carry as u64;
    }
    let mut fixed = [0; 5];
    fixed.copy_from_slice(&product[4..9]);
    fixed
}

#[test]
fn the_reference_knows_what_is_known() {
    let reference = Reference::new();
    // the first digits of pi/2 and of 2/pi in base 16
    assert_eq!(reference.half_pi[3], 0x921f_b544_42d1_8469);
    assert_eq!(
        reference.two_over_pi[..2],
        [0xa2f9_836e_4e44_1529, 0xfc27_57d1_f534_ddc0]
    );
    let (sine, cosine) = reference.sin_cos(0.5);
    // sin(1/2) and cos(1/2) to 64 bits after the point
    assert_eq!(sine.size[3], 0x7abb_a1d1_2c17_bfa1);
    assert_eq!(cosine.size[3], 0xe0a9_4032_dbea_7ced);
}
