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

## MATRIX: gw_matrix

- done `MATRIX-1 strided-vector` A vector over the memory of the caller, with length and stride at run time.
- done `MATRIX-2 envelope-cholesky` Cholesky factorisation and solves of a sparse matrix stored by rows, without allocation.
- done `MATRIX-3 envelope-places` The smallest envelope of a graph, with a checked size, and entries added by row and column.
- done `MATRIX-4 cuthill-mckee` The reverse Cuthill-McKee order of a graph, as one fixed function of it.

## SPAT: gw_spatial

- done `SPAT-1 box-index` A static index over boxes with `i32` or `i64` coordinates and one to three axes.
- done `SPAT-2 meeting` Every item whose box meets a box, by id.
- done `SPAT-3 within-distance` Every item within a distance of a box or a point, with exact squared distances.
- done `SPAT-4 nearest` The nearest items to a box or a point, also within a distance.
- done `SPAT-5 work-budget` A budget of node visits for every query, with a typed error when it is spent.
- done `SPAT-6 walk` A walk through the tree led by a visitor from outside, under the same budget.
- done `SPAT-7 reuse` Rebuilding and asking again without allocating.
