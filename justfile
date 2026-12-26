# `just jobs=N <recipe>` caps build and test parallelism for that run; unset leaves CARGO_BUILD_JOBS and
# NEXTEST_TEST_THREADS as inherited.
jobs := ""
export CARGO_BUILD_JOBS := if jobs != "" { jobs } else { env_var_or_default('CARGO_BUILD_JOBS', num_cpus()) }
export NEXTEST_TEST_THREADS := if jobs != "" { jobs } else { env_var_or_default('NEXTEST_TEST_THREADS', 'num-cpus') }

# x86-64 has fused multiply-add only when asked for; aarch64 always has it
fused := if arch() == "x86_64" { "-C target-cpu=x86-64-v3" } else { "" }

# quoted, since the path has backslashes on Windows
just := quote(just_executable())

# List all recipes
default:
    @just --list

# The tests. `just test`: all of them. `just test --changed`: only the crates changed against main and their dependents
# (all of them where `changedtests` is not installed).
test *flags:
    {{ if flags == "--changed" { "if command -v changedtests >/dev/null; then changedtests run; else " + just + " test-all; fi" } else { just + " test-all " + flags } }}

# Every test, then the doctests
test-all *args:
    cargo nextest run --workspace {{ args }}
    cargo test --workspace --doc

# The tests in a release build with fused multiply-add turned on, then a search for such an instruction in the assembly
contraction:
    RUSTFLAGS="{{ fused }}" cargo nextest run --workspace --release
    RUSTFLAGS="{{ fused }}" cargo rustc -p gw_math --release --test it -- -C codegen-units=1 --emit asm=target/gw_math.s
    grep -q mulsd target/gw_math.s || grep -q fmul target/gw_math.s
    ! grep -nE '\bv?fn?m(add|sub|la|ls)' target/gw_math.s

# The tests on WebAssembly; `runner` is a program that runs a WASI module
wasm runner="wasmtime":
    cargo build --workspace --release --target wasm32-unknown-unknown
    CARGO_TARGET_WASM32_WASIP1_RUNNER="{{ runner }}" cargo nextest run --workspace --release --target wasm32-wasip1

# The largest errors of sine and cosine against a reference, over so many inputs per range (the table in gw_math's README)
accuracy samples="4000000":
    GW_MATH_SAMPLES={{ samples }} cargo nextest run -p gw_math --release -E 'test(/^accuracy::/)'

# Every check that is not a test: format, Clippy, dependencies, licences, spelling, the crate map, no_std and wasm builds
lint:
    spl check

# Format the Rust and TOML files
fmt:
    cargo fmt --all
    taplo fmt

# A library has nothing to install: builds it as the release build of a dependent would
install:
    cargo build --workspace --profile deploy --locked

# Bring this checkout up to its branch on origin and build: refuses on local changes
deploy:
    test -z "$(git status --porcelain)" || { git status --short; echo "local changes: commit or drop them first"; exit 1; }
    git pull --ff-only
    just install
