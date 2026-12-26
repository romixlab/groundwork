# gw_math

Sine, cosine, square root, vectors, unit quaternions, and 3x3 matrices that give the same bits on every computer.

A program that runs on two computers and must reach the same result cannot use `f64::sin`. The standard library takes it from the system, and its last bit differs. On x86-64 Linux with glibc 2.44, `f64::sin` and this crate disagree on 3% of the inputs between -8 and 8. Once such a bit decides something, two computers show two results. This crate carries its own functions and never changes them.

```rust
use gw_math::{Vec3, sin_cos};

let (sine, cosine) = sin_cos(0.5);
assert_eq!(sine.to_bits(), 0x3fde_aee8_744b_05f0);
assert_eq!(cosine.to_bits(), 0x3fec_1528_065b_7d50);

let direction = Vec3::new(3.0, 0.0, 4.0).normalized()?;
assert_eq!(direction, Vec3::new(0.6, 0.0, 0.8));
# Ok::<(), gw_math::UnitError>(())
```

## What the crate contains

| Item | What it is |
|---|---|
| `sin`, `cos`, `sin_cos` | Sine and cosine of an `f64` in radians, frozen |
| `sqrt` | The correctly rounded square root of an `f64`, without `std` |
| `Vec2<T>`, `Vec3<T>` | Vectors of `f64` or `f32` |
| `UnitQuaternion<T>` | A rotation in space |
| `Mat3<T>` | A matrix of three rows and three columns |

The crate is `no_std` and has no dependencies. Its documentation says what is promised, what is not, and how fused multiply-add is kept out.

## How exact sine and cosine are

The error is measured in units in the last place (ulp). One ulp is the distance between two neighbouring numbers of the size of the exact value. Correct rounding means at most 0.5 ulp.

| Inputs | Largest error of `sin` | Largest error of `cos` |
|---|---|---|
| -π/4 to π/4 | 0.7217 ulp | 0.7609 ulp |
| -8 to 8 | 0.7700 ulp | 0.7540 ulp |
| -2^20 to 2^20 | 0.7626 ulp | 0.7933 ulp |
| All exponents from 10^-30 up | 0.7859 ulp | 0.7704 ulp |
| Within 8 ulp of a multiple of π/2, up to 2^20 of them | 0.5000 ulp | 0.5000 ulp |

Each row covers 4,000,000 inputs from a fixed sequence. The reference uses whole numbers with 256 bits after the point (`tests/it/reference.rs`). These are the largest errors seen, not proven bounds. Run `just accuracy 4000000` to measure them again.

## Which bits are fixed

The file `tests/it/golden_table.rs` lists inputs with the exact bits of their sine and cosine. It covers subnormal numbers, neighbours of the multiples of π/2, and arguments up to the largest `f64`. The file `tests/it/golden.rs` adds a digest over 4,194,304 inputs. All expected bits of sine and cosine come from the `libm` crate itself.

An infinity or a NaN is the only input where the result differs from `libm`. This crate always returns the NaN `0x7ff8_0000_0000_0000`. The NaN that `libm` computes has another sign on x86-64 than on aarch64.

## License

The crate is licensed under either of the Apache License, Version 2.0, or the MIT license, at your option. The files in `src/trig/` are derived from the `libm` crate, version 0.2.16, which is under the MIT license. Its notice is in `LICENSE-LIBM`, and it applies in addition.
