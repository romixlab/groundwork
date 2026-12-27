# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.2.1] - 2026-12-27

### Added

- gw_matrix: `VectorViewMut`, a vector with a stride in the memory of the caller (MATRIX-1).
- gw_matrix: `Envelope` factorises and solves sparse symmetric positive definite systems without allocating (MATRIX-2).
- gw_matrix: `Envelope::of_graph` finds the places of the entries, and `add` refuses all others (MATRIX-3).
- gw_matrix: `reverse_cuthill_mckee` orders a graph so that its envelope is small (MATRIX-4).

## [0.2.0] - 2026-12-27

### Added

- Workspace with the layers `numerics` and `physics`, and a crate map that is checked (INFRA-1).
- Checks for the rules of the README, described in CONTRIBUTING.md (INFRA-2).
- Continuous integration on x86-64 and aarch64 Linux, macOS, Windows, and WebAssembly (INFRA-3).
- gw_math: `sin`, `cos`, and `sin_cos` for `f64`, frozen with the bits of libm 0.2.16 (MATH-1).
- gw_math: `sqrt`, correctly rounded, without `std` (MATH-2).
- gw_math: `Vec2` and `Vec3` for `f64` and `f32` (MATH-3).
- gw_math: `UnitQuaternion` and `Mat3` for `f64` and `f32` (MATH-4).
- gw_spatial: `SpatialIndex`, a static index over `Aabb` boxes with `i32` or `i64` coordinates (SPAT-1).
- gw_spatial: `meeting` finds every item whose box meets a box (SPAT-2).
- gw_spatial: `within` finds every item within a distance, with exact squared distances (SPAT-3).
- gw_spatial: `nearest` and `nearest_within` find the nearest items; lower ids win ties (SPAT-4).
- gw_spatial: `Budget` limits each query to a number of node visits (SPAT-5).
- gw_spatial: `walk` leads a `Visitor` through the tree, for rays, zones, and other questions (SPAT-6).
- gw_spatial: `rebuild` and the `_into` queries reuse memory instead of allocating (SPAT-7).
