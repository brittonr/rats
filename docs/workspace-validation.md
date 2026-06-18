# Workspace validation

Use `tools/check-workspace.sh` from the repository root when host `cargo` is unavailable or when package-specific devshell selection matters.

```bash
./tools/check-workspace.sh metadata
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh ratcore-format
./tools/check-workspace.sh met-showcase
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh hygiene
./tools/check-workspace.sh quality
./tools/check-workspace.sh all
```

Supported labels are explicit. Unknown labels fail with an unsupported-label diagnostic that names the requested profile and supported alternatives. Missing prerequisites fail with a diagnostic naming the missing command or script, requested profile, requested scope, and supported alternatives.

## Validation profile matrix

| Profile | Scope | Exact command expansion | Evidence | Known blocker |
| --- | --- | --- | --- | --- |
| `metadata` | root workspace | `nix develop ./ratcore -c cargo metadata --locked --no-deps --format-version 1` | Cargo metadata JSON plus a wrapper receipt. | Requires `nix`. |
| `ratcore-format` | `ratcore` package | `nix develop ./ratcore -c cargo fmt --check -p ratcore` | Rustfmt status plus a wrapper receipt. | Requires `nix`; intentionally avoids root-wide fmt drift. |
| `ratcore` | `ratcore` package | `ratcore-format`, then `nix develop ./ratcore -c cargo test -p ratcore` | Rustfmt/test status plus wrapper receipts. | Requires `nix`. |
| `met-showcase` | Meteorite showcase | `nix develop ./meteorite -c cargo test -p met-showcase` from `meteorite/` | Showcase test status plus a wrapper receipt. | Requires `nix`. |
| `rat-showcase` | Subwayrat showcase | `nix develop ./ratcore -c cargo check -p rat-showcase` from the root workspace | Showcase compile status plus a wrapper receipt. | Requires `nix`; wrapper treats stale extern-location diagnostics as failures. |
| `hygiene` | active workspace docs/manifests | `bash tools/check-workspace-hygiene.sh .` | Stale-pattern status plus a wrapper receipt. | Archives and ignored local state are pruned intentionally. |
| `quality` | workspace static quality | `bash tools/pre-commit-octet.sh` | Octet/TigerStyle stable-ID result plus a wrapper receipt. | May report package-specific Octet debt; drain one package slice at a time. |
| `all` | safe aggregate | `metadata`, `ratcore`, `met-showcase`, `rat-showcase`, then `hygiene` | Receipts for each included profile. | Does not include `quality` because Octet debt is drained package-by-package. |

Validation receipt lines use this shape:

```text
validation receipt: profile=<profile> scope=<scope> command=<shell-quoted command> result=<pass|fail|blocked> blocker=<reason> docs=docs/workspace-validation.md
```

## Current showcase validation status

- `ratcore` runs through `ratcore/flake.nix` and executes `cargo fmt --check -p ratcore` plus `cargo test -p ratcore`.
- `met-showcase` runs through `meteorite/flake.nix` and executes `cargo test -p met-showcase` from the Meteorite workspace.
- `rat-showcase` runs through the root workspace using the `ratcore` devshell toolchain. The wrapper uses a rustc-wrapper-free validation target directory and clears inherited rustc wrapper settings before invoking Cargo so the devshell's sccache wrapper cannot leave stale missing-artifact diagnostics behind a successful Cargo exit. If Cargo still emits `extern location ... does not exist`, the wrapper treats that diagnostic as a package-check failure.
- `hygiene` runs `tools/check-workspace-hygiene.sh` and reports stale active-workspace patterns: direct SSH `ratcore` dependencies, old `showcase` package names, and outdated showcase package commands. The classification inventory and positive/negative self-test evidence live in `docs/workspace-hygiene.md`.
- `quality` runs the Octet/TigerStyle stable-ID gate through `tools/pre-commit-octet.sh`; treat failures as package-slice evidence rather than root-wide cleanup permission.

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

## Validation tooling evidence

| Check | Result | Evidence |
| --- | --- | --- |
| Help/profile discovery | Passed | `./tools/check-workspace.sh --help` lists `metadata`, `ratcore`, `ratcore-format`, `met-showcase`, `rat-showcase`, `hygiene`, `quality`, and `all`. |
| Unsupported profile diagnostic | Passed | `./tools/check-workspace.sh unsupported-quality-target` exits non-successfully and reports `requested profile=unsupported-quality-target` plus supported alternatives. |
| Missing prerequisite diagnostic | Passed | Running `metadata` with `nix` hidden exits non-successfully and reports `missing prerequisite: nix; requested profile=metadata scope=workspace`. |
| Metadata profile | Passed | `./tools/check-workspace.sh metadata` emits a validation receipt for `cargo metadata --locked --no-deps --format-version 1`. |
| Ratcore formatting profile | Passed | `./tools/check-workspace.sh ratcore-format` emits a validation receipt for `cargo fmt --check -p ratcore`. |
| Hygiene profile and self-test | Passed | `./tools/check-workspace-hygiene.sh --self-test` covers positive and negative fixtures; `./tools/check-workspace.sh hygiene` emits a workspace receipt. |
| Quality profile | Passed | `./tools/check-workspace.sh quality` accepts the current Octet stable-ID baseline and emits a workspace receipt. |

## Workspace stabilization evidence

| Profile | Baseline / post-change result | Evidence and blocker status |
| --- | --- | --- |
| Command matrix inventory | Passed | README, `tools/check-workspace.sh --help`, and this document all list the same supported profiles and exact command expansions. |
| Safe aggregate gate | Passed | `./tools/check-workspace.sh all` ran `metadata`, `ratcore`, `met-showcase`, `rat-showcase`, and `hygiene` successfully. |
| Lockfile freshness | Updated | The Meteorite showcase check refreshed `meteorite/Cargo.lock` so `met-docking` records its current `ratcore` path dependency. |
| Formatting status | Passed for focused gate | `./tools/check-workspace.sh ratcore-format` passed. Root-wide formatting remains intentionally deferred because the repository has pre-existing Meteorite formatting drift; use package-scoped format checks unless a dedicated normalization change owns the churn. |
| Unsupported label diagnostic | Passed | `./tools/check-workspace.sh unsupported-quality-target` failed closed with `requested profile=unsupported-quality-target` and supported alternatives. |
| Missing prerequisite diagnostic | Passed | `metadata` with `nix` hidden failed closed with `missing prerequisite: nix; requested profile=metadata scope=workspace`. |
| Static quality baseline | Passed | `./tools/check-workspace.sh quality` accepted the current Octet stable-ID baseline; package-specific Octet debt remains tracked by stable IDs rather than broad cleanup churn. |
