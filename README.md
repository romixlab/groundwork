# groundwork

[![CI](https://github.com/romixlab/groundwork/actions/workflows/ci.yml/badge.svg?branch=next)](https://github.com/romixlab/groundwork/actions/workflows/ci.yml)
[![spirit level](.github/spl-badge.svg)](https://spl.vhrd.tech/tiers/big/)

Mathematics and physics in Rust that give the same bits on every computer.

The crates are small and neutral. They know nothing about the program that uses them. Each one is named `gw_*` and belongs to one of two layers: `numerics` (numbers, geometry, solvers) or `physics` (laws and property data).

## Rules for every crate

- **Equal bits on x86-64 and aarch64.** Code that decides something uses only `+ - * /` and `sqrt` in `f64`. There is no fast-math and no contraction to fused multiply-add. The number and order of iterations are fixed. No result depends on the order in which threads finish or on a random hash seed.
- **Frozen functions.** Elementary functions such as sine are part of `gw_math`. A released function never changes its bits. A better version gets a new name.
- **Exact decisions.** A yes or no in geometry comes from whole numbers. Predicates are generic over the integer type, and no crate assumes a unit of length.
- **Counted work.** A limit on work counts operations. It never reads a clock.
- **No panic on input.** Input that cannot be used gives a typed error.
- **Few dependencies.** No C libraries, no build scripts, and default features off. Crates that only hold types are `no_std` with `alloc`.
- **Units in types.** Physical quantities carry their unit in the type.

## Crates

<!-- spirit-level:crates -->
| Crate | Layer | Description |
|---|---|---|
| [`gw_math`](crates/numerics/gw_math) | numerics | Sine, cosine, square root, vectors, unit quaternions and 3x3 matrices with the same bits on every computer |
| [`gw_matrix`](crates/numerics/gw_matrix) | numerics | Cholesky factorisation of sparse symmetric matrices by rows and the order that keeps it small, without allocation |
| [`gw_spatial`](crates/numerics/gw_spatial) | numerics | A static index over boxes with whole-number coordinates: what meets a box, what is near it, and what is nearest |
<!-- /spirit-level:crates -->

`CONTRIBUTING.md` says which tool checks which rule. `FEATURES.md` says what is done and what is planned.

## License

Licensed under either of the Apache License, Version 2.0 (`LICENSE-APACHE`) or the MIT license (`LICENSE-MIT`), at your option.
