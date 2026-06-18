# Workspace validation

Use `tools/check-workspace.sh` from the repository root when host `cargo` is unavailable or when package-specific devshell selection matters.

```bash
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh met-showcase
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh hygiene
./tools/check-workspace.sh all
```

Supported labels are explicit. Unknown labels fail with an unsupported-label diagnostic and list the accepted labels.

## Current showcase validation status

- `ratcore` runs through `ratcore/flake.nix` and executes `cargo fmt --check -p ratcore` plus `cargo test -p ratcore`.
- `met-showcase` runs through `meteorite/flake.nix` and executes `cargo test -p met-showcase` from the Meteorite workspace.
- `rat-showcase` runs through the root workspace using the `ratcore` devshell toolchain. The wrapper uses a rustc-wrapper-free validation target directory and clears inherited rustc wrapper settings before invoking Cargo so the devshell's sccache wrapper cannot leave stale missing-artifact diagnostics behind a successful Cargo exit. If Cargo still emits `extern location ... does not exist`, the wrapper treats that diagnostic as a package-check failure.
- `hygiene` runs `tools/check-workspace-hygiene.sh` and reports stale active-workspace patterns: direct SSH `ratcore` dependencies, old `showcase` package names, and outdated showcase package commands. The classification inventory and positive/negative self-test evidence live in `docs/workspace-hygiene.md`.

The legacy `subwayrat/flake.nix` still assumes a standalone `ratcore` package manifest and can fail against the unified root-workspace `ratcore` dependency. Use the root wrapper until that legacy flake is updated separately.

## Quality drain evidence queue

Use one package-scoped slice per Octet/TigerStyle quality drain. Record the package, baseline command/result, finding class, behavior-preserving tests, post-change command/result, and any remaining blocker before moving to another package.

| Package slice | Baseline evidence | Findings addressed | Tests and validation | Remaining blocker / next action |
| --- | --- | --- | --- | --- |
| `ratcore` snapshot docs/manual tests | Commit hook baseline failed on `bash ./tools/pre-commit-octet.sh` with new stable ID `b3:f74530f6150ca62c`: `ratcore/src/manual/tests.rs` was 320 lines, exceeding the 300-line Octet file-length limit. | Moved checked-in artifact assertion data into `ratcore/src/manual/doc/assertions.rs`, kept generated-doc validation table-driven, and kept the test shell under the Octet line limit without suppressing the finding. | Positive checks: `./tools/check-workspace.sh ratcore` passed with 141 unit tests and 6 doc tests. Negative checks: stale hash, missing page/manifest entry, stale generated document, and unsupported workspace label `./tools/check-workspace.sh unsupported-quality-target` fail with deterministic diagnostics. Octet: `bash ./tools/pre-commit-octet.sh` accepted the current baseline. | Root-wide Octet still reports pre-existing debt in other packages; continue with a new package slice rather than broad workspace churn. |

Focused quality commands:

```bash
bash ./tools/pre-commit-octet.sh
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh unsupported-quality-target
```
