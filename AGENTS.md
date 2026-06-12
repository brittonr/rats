# Agent Notes

## Layout
- This is the combined Cargo workspace for `ratcore`, `subwayrat`, and `meteorite`.
- Root members live under `ratcore/`, `subwayrat/crates/rat-*`, `subwayrat/crates/rat-showcase`, `meteorite/crates/met-*`, `meteorite/crates/meteorite`, and `meteorite/crates/met-showcase`.
- `ratcore` is the shared pure-logic crate used by both UI stacks.

## Build
- From this directory, use the Rust toolchain path from `subwayrat/.cargo-check.sh` or enter a dev shell with cargo/rustc/gcc.
- Quick workspace shape check: `cargo metadata --no-deps --format-version 1`.
- Showcase package names are `rat-showcase` and `met-showcase`; old package name `showcase` was split to avoid duplicate Cargo package names in the unified workspace.

## Gotchas
- Keep `ratcore` as a path dependency in workspace manifests; do not reintroduce the old SSH git dependency inside `subwayrat`.
- The subdirectories still carry their original flake/workspace files for local compatibility, but the root `Cargo.toml` is the unified workspace entrypoint.
- Root `cargo fmt --check` currently reports pre-existing meteorite formatting diffs; use package-scoped fmt checks for touched crates unless intentionally normalizing meteorite formatting.
- Root Octet config lives in `dylint.toml`; `.cargo/config.toml` supplies `DYLINT_RUSTFLAGS` so Octet lints are promoted to deny during `cargo-octet` runs.
