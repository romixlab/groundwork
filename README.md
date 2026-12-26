# groundwork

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

## License

Licensed under either of the Apache License, Version 2.0 (`LICENSE-APACHE`) or the MIT license (`LICENSE-MIT`), at your option.
