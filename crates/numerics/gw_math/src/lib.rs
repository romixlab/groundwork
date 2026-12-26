//! Mathematics with the same bits on every computer.
//!
//! [`sin`], [`cos`], and [`sin_cos`] are copied from version 0.2.16 of the `libm` crate and frozen. [`sqrt`] is
//! correctly rounded. [`Vec2`], [`Vec3`], [`UnitQuaternion`], and [`Mat3`] are built from `+ - * /` and the square root
//! alone, for `f64` and `f32`.
//!
//! ```
//! use gw_math::{UnitQuaternion, Vec3};
//!
//! let turn = UnitQuaternion::from_axis_angle(Vec3::new(0.0, 0.0, 1.0_f64), 0.5)?;
//! let p = turn.rotate(Vec3::new(1.0, 0.0, 0.0));
//! // the same 128 bits on x86-64, on aarch64, and on WebAssembly
//! assert_eq!(p.x.to_bits(), 0x3fec_1528_065b_7d50);
//! assert_eq!(p.y.to_bits(), 0x3fde_aee8_744b_05f0);
//! # Ok::<(), gw_math::UnitError>(())
//! ```
//!
//! # What is promised
//!
//! - **Equal bits.** The same input gives the same bits on every supported target, in every build profile, with every
//!   processor feature turned on or off.
//! - **Frozen functions.** A released function never changes its bits. A better one gets a new name. This holds for the
//!   order of operations in the vectors, quaternions, and matrices too.
//! - **No panic.** Every input gives a number or a typed error.
//! - **`no_std`,** no allocation, and no dependencies.
//!
//! # What is not promised
//!
//! - **Correct rounding of sine and cosine.** The largest error seen is 0.7933 units in the last place, in 20 million
//!   inputs. The bits may therefore differ from those of another library that is just as good.
//! - **The bits of a NaN out of the vectors, quaternions, and matrices.** Processors choose the sign and the payload of a
//!   NaN differently, and so may the compiler. [`sin`], [`cos`], [`sin_cos`], and [`sqrt`] do return one fixed NaN.
//! - **Exact decisions.** The sign of a rounded cross product can be wrong. A decision needs whole numbers.
//! - **Builds with changed arithmetic.** The promise ends with compiler flags that allow contraction or fast maths in
//!   LLVM (`-C llvm-args=-fp-contract=fast`), or when the program changes the rounding mode or flushes subnormal numbers
//!   to zero.
//!
//! # Why the compiler does not fuse operations
//!
//! A fused multiply-add rounds once where `a * b + c` rounds twice, so it changes bits. Rust never fuses on its own: it
//! gives LLVM each operation without the `contract` flag, and only `f64::mul_add` asks for the fused one. Four checks
//! hold this:
//!
//! 1. `f64::mul_add` is a disallowed method for Clippy in this workspace.
//! 2. A test computes `a * a - b` where the fused result is not zero and the rounded one is.
//! 3. The digests in `tests/it/golden.rs` run in debug and in release builds, on x86-64 with the instructions for fused
//!    operations turned on, and on aarch64, which always has them.
//! 4. `just contraction` compiles the tests to assembly and searches it for a fused instruction.
//!
//! # Supported targets
//!
//! The tests run on x86-64 (Linux and Windows), aarch64 (Linux and macOS), and WebAssembly. The crate builds for other
//! targets, but nothing checks their bits. A 32-bit x86 without SSE2 is refused at compile time, because its
//! floating-point unit rounds to 80 bits.

#![no_std]

#[cfg(all(target_arch = "x86", not(target_feature = "sse2")))]
compile_error!("gw_math needs SSE2 on x86: the x87 unit rounds to 80 bits, and the results would differ");

mod matrix;
mod nan;
mod quaternion;
mod real;
mod sqrt;
mod trig;
mod vector;

pub use matrix::{Mat3, SingularMatrix};
pub use quaternion::UnitQuaternion;
pub use real::Real;
pub use sqrt::sqrt;
pub use trig::{cos, sin, sin_cos};
pub use vector::{UnitError, Vec2, Vec3};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
