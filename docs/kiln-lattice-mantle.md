# Kiln, Cairn, Mantle, and Lattice Architecture (`brittonr/rats`)

This document describes how `brittonr/rats` integrates with the OnixStack
platform layer: **Kiln** narrow claim-unit coordination and verification
dispatch, **Cairn** specification and policy compliance, **Mantle** zero-Nix
devshells and manifests, and **Lattice** typed workflow DAGs.

## 1. Kiln Narrow Claim Units (`.cairn/claim-units.ncl`)

`.cairn/claim-units.ncl` (schema `v1`) partitions the 70-crate unified Cargo
workspace and surrounding repository trees into narrow exclusive claim units so
multiple agents can edit disjoint crates and subsystems concurrently without
falling back to whole-repo (`.`) claims.

| Category | Declared Patterns |
| --- | --- |
| Workspace crates (70 total) | `ratcore`, `crates/*` (5), `xtask` (1), `subwayrat/crates/*` (38), `meteorite/crates/*` (19), `iced/crates/*` (5), `splat/crates/*` (1) |
| Mobile & auxiliary trees | `mobile/folio/app`, `mobile/folio/deploy`, `mobile/folio/engine`, `mobile/folio-cutover`, `mobile/iced-showcase-mobile`, `mobile/iced-workbench-mobile`, `mobile/met-showcase-mobile` |
| Platform, tooling & docs | `workflows`, `tools`, `kiln`, `lib`, `themes`, `references/*`, `vendor/*`, `cairn-policy`, `docs`, `subwayrat/docs`, `.github`, `.cairn/changes/*`, `.cairn/specs/*` |
| Generated (excluded from overlap) | `Cargo.lock`, `flake.lock`, sub-workspace lockfiles/build plans, `docs/generated/**`, `cairn-policy/generated/*`, `tools/octet-baseline-stable-ids.txt`, `*.generated.{toml,json}` |
| Shared-append (multi-holder) | `Cargo.toml`, `flake.nix`, `mantle.ncl`, `mantle.devshell.ncl`, `docs/package-inventory.tsv`, sub-workspace `Cargo.toml`, `**/src/lib.rs` |

### Local Claim-Unit Validation

```console
nickel typecheck .cairn/claim-units.ncl
mantle eval .cairn/claim-units.ncl >/dev/null
cairn footprints kiln-claims <change-id> --root . --repo brittonr/rats
```

Agents claim narrow scopes before editing (`kiln-fleet claim --scope 'brittonr/rats <unit>'`
or `--from-diff` / `--from-cairn <change>`), report touched files during
multi-unit work, and release claims upon handoff.

## 2. Kiln Enrollment, Verification, and Mantle Build Profiles

Operator-owned Kiln dispatch contracts live under `kiln/`:

- [`kiln/verification-profile.ncl`](../kiln/verification-profile.ncl) (`kiln.verification-profile.v1`):
  Declares the verified zero-Nix command set (`mantle-devshell-zero-nix`,
  `mantle-manifest-eval`, `kiln-claim-units-eval`, `cairn-policy-check`,
  `metadata`, `ratcore`, `rats-verify`, `splat-core`, `subwayrat-core`,
  `meteorite-core`, `iced-core`, `rats-telemetry`, `hygiene`, `quality-octet`,
  `host-portability-matrix-policy`, `performance-short`), explicit output and
  timeout budgets, protected governance paths, the pinned Cairn policy binding,
  and Lattice workflow DAG mappings.
- [`kiln/mantle-build-profile.ncl`](../kiln/mantle-build-profile.ncl) (`mantle-build-v1`):
  Binds Kiln's Mantle build provider (`mantle.build-request.v1`,
  `mantle.build-observation.v1`, `mantle.build-receipt.v1`,
  `crunch-build-report-v1`) to `brittonr/rats`'s Mantle manifest (`mantle.ncl`),
  zero-Nix devshell (`mantle.devshell.ncl`, `tools/mantle_shell.nu`), primary
  workspace packages (`rat-showcase`, `met-showcase`, `iced-showcase`,
  `rats-xtask`), and required build non-claims.

Operator enrollment of the canonical checkout (`/home/brittonr/git/rats`) is
performed by the host operator/coordinator via Kiln's enrollment RPC; profiles
checked into `kiln/` are declarative contracts and never self-enroll or prove
execution on their own.

```console
nickel typecheck kiln/verification-profile.ncl kiln/mantle-build-profile.ncl
mantle eval kiln/verification-profile.ncl >/dev/null
mantle eval kiln/mantle-build-profile.ncl >/dev/null
kiln-fleet render-verification-profile --repository brittonr/rats
```

## 3. Cairn Policy Compliance (`cairn-policy/`)

`cairn-policy/` overlays `rats-default` traceability roots in
[`cairn-policy/default.ncl`](../cairn-policy/default.ncl) on top of pinned
upstream Cairn policy sources (`contracts.ncl`, `upstream-default.ncl`,
`lifecycle-store-contracts.ncl`, `nominal-evidence-identities.ncl`; see
[`cairn-policy/PROVENANCE.md`](../cairn-policy/PROVENANCE.md)). This preserves
all required upstream workflow profiles (`spec-driven`, `assurance`,
`no-spec-delta`, and `outcome-machine`) so `cairn check --root .` validates all
active `.cairn/changes/*` and `.cairn/specs/*` cleanly.

```console
cairn policy export --source cairn-policy/default.ncl --output cairn-policy/generated/cairn-policy.json --check
cairn policy compat
cairn check --root .
```

## 4. Mantle Zero-Nix Devshell and Manifest

`brittonr/rats` replaces legacy `nix develop` devshell invocation (which blocks
on remote Nix substituters) with a declarative Mantle setup:

- `lib/repo_manifest.ncl`: canonical `mantle.repo.v1` contract.
- `mantle.devshell.ncl`: declarative `mantle.devshell.v1` toolset covering Rust,
  WASM/browser, mobile, and OnixStack CLIs (`mantle`, `cairn`, `lattice`,
  `kiln-fleet`, `nickel`, `nu`, `cargo-octet`).
- `mantle.ncl`: unified `mantle.repo.v1` manifest declaring packages, zero-Nix
  checks, ratchets, and Lattice workflow pointers.
- `tools/mantle_shell.nu` and `tools/nix_elimination_ratchet.nu`: pure-Nushell
  devshell resolver (`--check --json`, `--print-env`, `--exec`, `--profile`)
  and monotonic ratchet enforcing `nix_invocations == 0` across workspace
  entrypoints (with legacy `nix develop` reachable only via explicit
  `RATS_USE_NIX=1`).

## 5. Lattice Workflow DAGs (`workflows/`)

Multi-stage verification and platform ratchets are orchestrated as typed
Lattice Nickel DAGs under `workflows/` using shared contracts
(`workflows/shared_contracts.ncl`), parallel fan-out lanes, `Merge(All)`
barriers, and explicit `Condition` verdict gates:

| Workflow | Verdict Env | Purpose |
| --- | --- | --- |
| `workflows/verify-workspace.ncl` | `RATS_VERIFY_VERDICT` | Parallel workspace crate tests (`ratcore`, `rats-verify`, `splat-core`, `subwayrat-core`, `meteorite-core`, `iced-core`, `mobile-folio`, `rats-telemetry`, `hygiene`) |
| `workflows/performance-suite.ncl` | `RATS_PERF_VERDICT` | Parallel native/browser performance and telemetry bottleneck suites |
| `workflows/browser-and-portability.ncl` | `RATS_PORTABILITY_VERDICT` | Preflight portability matrix check + parallel native, WASM, and browser delivery lanes |
| `workflows/quality-and-octet.ncl` | `RATS_QUALITY_VERDICT` | Parallel Octet/TigerStyle gate, hygiene, terminal boundaries, downstream authority, and differential proptests |
| `workflows/mantle-kiln-ratchet.ncl` | `RATS_PLATFORM_VERDICT` | Zero-Nix Mantle devshell check, `mantle.ncl` eval, `.cairn/claim-units.ncl` eval, and `cairn check --root .` (with 6h schedule trigger) |
| `workflows/rats-master.ncl` | `RATS_MASTER_VERDICT` | Master composition DAG converging all suites at a final verdict gate |

Validate any workflow locally without mutating external state:

```console
lattice lint --strict workflows/<name>.ncl
lattice plan workflows/<name>.ncl
lattice sim --all-branches workflows/<name>.ncl
```
