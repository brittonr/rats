# Agent Notes

## Build
- `nix flake check -L` is the authoritative local-first CI entrypoint. It runs build, tests, rustfmt, strict clippy, and Octet.
- For ad-hoc local Rust commands outside the flake, use `nix shell nixpkgs#cargo nixpkgs#rustc nixpkgs#gcc`; omitting `gcc` causes link failures during `cargo test`.

## Lint Policy
- `src/lib.rs` is the crate-level lint policy surface: `missing_docs`, `clippy::all`, `clippy::pedantic`, and `clippy::undocumented_unsafe_blocks` are all denied.
- Root `../dylint.toml` denies every Octet lint for the combined workspace. In the combined `../Cargo.toml` workspace, `[workspace.metadata.octet]` carries the canonical Octet settings while `[workspace.metadata.tigerstyle]` remains a legacy compatibility alias.

## Nix
- `flake.nix` uses `crane`, `rust-overlay`, and the `git+ssh://git@github.com/OnixResearch/octet.git` input. New checks should be added under `checks.<system>` so `nix flake check` stays the one command that matters.
