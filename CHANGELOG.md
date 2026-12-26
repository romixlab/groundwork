# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Workspace with the layers `numerics` and `physics`, and a crate map that is checked (INFRA-1).
- Checks for the rules of the README, described in CONTRIBUTING.md (INFRA-2).
- Continuous integration on x86-64 and aarch64 Linux, macOS, Windows, and WebAssembly (INFRA-3).
- gw_math: `sin`, `cos`, and `sin_cos` for `f64`, frozen with the bits of libm 0.2.16 (MATH-1).
- gw_math: `sqrt`, correctly rounded, without `std` (MATH-2).
- gw_math: `Vec2` and `Vec3` for `f64` and `f32` (MATH-3).
- gw_math: `UnitQuaternion` and `Mat3` for `f64` and `f32` (MATH-4).
