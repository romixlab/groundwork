# Contributing

The rules of the README bind every crate. A tool checks a rule where it can. The rest is for the reviewer.

## What the tools check

`just lint` runs all checks of this table except the tests, and continuous integration runs both.

| Rule | Check |
|---|---|
| Equal bits | Golden tests on x86-64 and aarch64 Linux, macOS, Windows, and WebAssembly, in debug and release builds |
| Only `+ - * /` and `sqrt` | `disallowed-methods` in `clippy.toml` and the lint `float-determinism` refuse `f64::sin`, `f64::powf`, and the like |
| No fused multiply-add | `f64::mul_add` is disallowed; `just contraction` searches the assembly |
| No random hash seed | `disallowed-types` refuses `HashMap` and `HashSet` |
| Frozen functions | Tables and digests of exact bits in `tests/it/golden.rs` |
| No clock | `disallowed-methods` refuses `Instant::now` and `SystemTime::now` |
| No build scripts | `[bans.build]` in `deny.toml`, with an empty list of exceptions |
| No C libraries | The lint `no-sys-crates` |
| Default features off | The lint `default-features-off` |
| Layers | `crates.toml` and the lint `layer-edges`: `numerics` never depends on `physics` |
| `no_std` and WebAssembly | The lints `cargo-no-std` and `cargo-wasm` build the crates that the map marks |
| No unsafe code | Forbidden in the workspace; the map marks the exception, the square root instruction in `gw_math` |

## What a reviewer looks at

- **Decisions.** A yes or no in geometry comes from whole numbers, never from the sign of a rounded float.
- **Order.** Sums and iterations run in a fixed order and a fixed number. Nothing depends on which thread finishes first.
- **Expected bits.** A changed line in a golden test is refused when the function is released. New lines are welcome.
- **NaN.** The bits of a NaN never reach a result that is stored or compared. They depend on the processor and the optimiser.
- **Panics.** An input that cannot be used gives a typed error. Look at each index, division of whole numbers, and `expect`.
- **Limits.** A limit on work counts operations, and its name and unit say which.
- **Units.** A physical quantity has its unit in its type. A crate that assumes a unit of length in a bare number is refused.
- **Neutrality.** The code and its text say nothing about the programs that use the crate.
- **Copied code.** The licence allows it, the notice is kept beside it, and the version it was copied from is named.

## License of contributions

Unless you state otherwise, a contribution that you submit for inclusion is licensed as the README says, under both licences, without any additional terms.
