# AGENTS.md

Rules for coding agents and people in this repository. The rules of the README bind every crate; this file says how to work with them. CONTRIBUTING.md says which check holds which rule.

## Layout

- `crates.toml`: the crate map. It gives each crate a layer and says what the crate promises.
- `crates/numerics/`: numbers, geometry, and solvers. A crate here depends only on this layer.
- `crates/physics/`: laws and property data. A crate here may use both layers.
- `FEATURES.md`: the only place that says what is done and what is planned.
- `CHANGELOG.md`: what changed for a user of the crates.

## Commands

| Command | What it does |
|---|---|
| `just test` | All tests in a debug build, and the doctests |
| `just test --changed` | The tests of the crates changed against main |
| `just lint` | Every check that is not a test (`spl check`) |
| `just fmt` | Formats Rust and TOML files |
| `just contraction` | The tests with fused multiply-add available, and a search for it in the assembly |
| `just wasm` | The WebAssembly build and the tests on it; needs `wasmtime` |
| `just accuracy` | The errors of sine and cosine, for the table in the README of `gw_math` |

`just jobs=4 <recipe>` caps the parallel jobs. Install `spl` with `cargo install --locked --git https://github.com/romixlab/spirit_level spirit_level_cli`.

## Add a crate

1. Add its line to `crates.toml`: the layer, `deps`, `deterministic = true`, and `no_std = true` where it holds.
2. Create `crates/<layer>/gw_<name>/` with `Cargo.toml`, `README.md`, and `src/lib.rs`. The workspace finds it by its folder.
3. Take the shared keys from the workspace: `version`, `edition`, `rust-version`, `repository`, and `[lints] workspace = true`. Add `publish = false`, a `description`, and `license = "MIT OR Apache-2.0"`.
4. List every dependency in `[workspace.dependencies]` with `default-features = false`.
5. Put the integration tests into one binary, `tests/it/main.rs`, with one module per subject.
6. Run `spl check --fix`. It writes the crate table of the README.
7. Give the crate an area in `FEATURES.md`.

## Write code that gives equal bits

- Use only `+ - * /` and `gw_math::sqrt` on floats. Take sine and cosine from `gw_math`.
- Write sums and products in a fixed order. The order is part of the result.
- Decide geometry in whole numbers. Never decide by the sign of a rounded float.
- Return a typed error instead of a NaN. The bits of a NaN depend on the processor and on the optimiser, even those of `f64::NAN`.
- Give each crate golden tests: inputs with exact output bits, and a digest over a fixed sequence.

## Change a frozen function

Never. Everything in `crates/numerics/gw_math/src/trig/` is frozen. A golden test that fails there shows a mistake in the change, not in the expected bits. A better function gets a new name, and the old one stays.

## Text

- The repository is public. Write neutrally, without "we", names of people, or names of other projects that use it.
- Every CHANGELOG entry is one line of at most 20 words under `[Unreleased]`, with its feature id.
- A feature id (`MATH-1`) is never renumbered or reused.
- Each commit makes one change. Its subject reads `type(scope): change`, has at most 72 characters, and its body says how it was tested.
