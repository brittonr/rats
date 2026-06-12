# Workspace validation

Use `tools/check-workspace.sh` from the repository root when host `cargo` is unavailable or when package-specific devshell selection matters.

```bash
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh met-showcase
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh all
```

Supported labels are explicit. Unknown labels fail with an unsupported-label diagnostic and list the accepted labels.

## Current showcase validation status

- `ratcore` runs through `ratcore/flake.nix` and executes `cargo fmt --check -p ratcore` plus `cargo test -p ratcore`.
- `met-showcase` runs through `meteorite/flake.nix` and executes `cargo test -p met-showcase` from the Meteorite workspace.
- `rat-showcase` runs through the root workspace using the `ratcore` devshell toolchain. The wrapper uses a rustc-wrapper-free validation target directory and clears inherited rustc wrapper settings before invoking Cargo so the devshell's sccache wrapper cannot leave stale missing-artifact diagnostics behind a successful Cargo exit. If Cargo still emits `extern location ... does not exist`, the wrapper treats that diagnostic as a package-check failure.

The legacy `subwayrat/flake.nix` still assumes a standalone `ratcore` package manifest and can fail against the unified root-workspace `ratcore` dependency. Use the root wrapper until that legacy flake is updated separately.
