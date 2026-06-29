## Why

The Subwayrat Ratzilla web shell currently proves only the wasm typecheck path. Fresh validation shows:

- `nix develop ./meteorite -c cargo check --target wasm32-unknown-unknown -p ratcore -p rat-canvas -p rat-widgets -p rat-ratzilla` passes.
- `nix develop ./ratcore -c cargo test -p rat-ratzilla` passes.
- `nix develop ./meteorite -c cargo build --target wasm32-unknown-unknown -p rat-ratzilla` fails at link time with unresolved `critical-section` symbols: `_critical_section_1_0_acquire` and `_critical_section_1_0_release`.
- `trunk` is not present in the current dev shell, so the checked-in `Trunk.toml`/`index.html` browser bundle path is not validated.
- `subwayrat/.cargo-check.sh` points at stale Nix store toolchain paths and fails with `cargo: command not found`.

This means Subwayrat has a promising web-renderer shell but not a proven browser-renderable wasm artifact. The evidence should be corrected before the web renderer is treated as working.

## What Changes

- Make `rat-ratzilla` link successfully for `wasm32-unknown-unknown` by resolving the `critical-section` backend required by the ratatui/Ratzilla dependency graph or by removing the feature path that requires it.
- Add a maintained browser bundle validation path for `rat-ratzilla`, including Trunk availability in the selected dev shell or an equivalent wrapper profile.
- Replace or bypass the stale hard-coded `subwayrat/.cargo-check.sh` path with repository-owned validation commands that survive toolchain store-path changes.
- Update web-renderer evidence so it distinguishes typecheck, linked wasm build, browser bundle, native smoke tests, unsupported native-only examples, and any remaining assumptions.

## Impact

- **Files**: root/Subwayrat workspace manifests, `subwayrat/crates/rat-ratzilla` manifest/assets, Nix devshell or validation wrapper files, `docs/subwayrat-web-renderer.md`, `docs/workspace-validation.md`, and this Cairn change package.
- **Testing**: wasm typecheck, linked wasm build, Trunk/browser bundle build, native `rat-ratzilla` tests, positive/negative input adapter tests, and a negative regression check for missing wasm critical-section support or missing browser-bundle tooling.
