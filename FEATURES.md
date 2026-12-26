# Features

Each feature has an id that is never renumbered or reused. The status is done, in progress, or planned.

## INFRA: workspace, checks, and continuous integration

- done `INFRA-1 workspace` A Cargo workspace with two layers, `numerics` and `physics`, held to the crate map in `crates.toml`.
- done `INFRA-2 rule-checks` The rules of the README as checks of Clippy, cargo-deny, and spirit_level (CONTRIBUTING.md).
- in progress `INFRA-3 platforms` The tests on x86-64 and aarch64 Linux, macOS, Windows, and WebAssembly at GitHub.

## MATH: gw_math

- done `MATH-1 sine-cosine` Frozen `sin`, `cos`, and `sin_cos` for `f64`, with the bits of libm 0.2.16.
- done `MATH-2 square-root` A correctly rounded `sqrt` without `std`.
- done `MATH-3 vectors` `Vec2` and `Vec3` for `f64` and `f32`.
- done `MATH-4 rotations` `UnitQuaternion` and `Mat3` for `f64` and `f32`.
- planned `MATH-5 more-functions` Frozen `atan2`, `exp`, `ln`, and `pow`.
