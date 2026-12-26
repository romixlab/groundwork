//! The one NaN that this crate returns.

use core::hint::black_box;

/// The NaN with the bits `0x7ff8_0000_0000_0000`.
///
/// The compiler may exchange a NaN that it knows of for any other. It turns `if x >= 0.0 { root(x) } else { f64::NAN }`
/// into the bare square root, whose NaN has another sign on x86-64 than on aarch64. Here it does not know: the bits are
/// a whole number that it cannot see through.
#[cold]
pub(crate) fn fixed_nan() -> f64 {
    f64::from_bits(black_box(0x7ff8_0000_0000_0000))
}
