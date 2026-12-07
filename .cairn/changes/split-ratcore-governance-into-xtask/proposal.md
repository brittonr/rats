## Why

`ratcore` is published as the shared pure-logic kernel (`docs/package-inventory.tsv`: `public-library`, `preview`, `approved`), yet roughly 30k of its ~95k Rust lines audit the Rats workspace itself rather than provide headless UI behavior:

| Public module | Source | Lines |
| --- | --- | --- |
| `ratcore::host_portability` | `ratcore/src/host_portability.rs`, `ratcore/src/host_portability/` | ~7.0k |
| `ratcore::renderer_parity`, `ratcore::renderer_target_policy` | `ratcore/src/renderer/` | ~4.4k |
| `ratcore::ratatui_integration` | `ratcore/src/ratatui/` | ~1.6k |
| `ratcore::showcase_fixtures` | `ratcore/src/catalog/` | ~4.0k |
| `ratcore::arlan_vault` | `ratcore/src/vault/` | ~5.1k |
| `ratcore::snapshot_docs` | `ratcore/src/manual/` | ~1.9k |
| `ratcore::subwayrat_web_renderer` (evidence part) | `ratcore/src/subwayrat_web/proof.rs` and evidence builders | part of ~1.3k |
| `ratcore::interaction_replay` (evidence bundles) | `ratcore/src/evidence/outputs/`, `ratcore/src/evidence/widgets/` | part of ~4.7k |

These modules encode this repository's package inventory, renderer scopes, showcase fixture catalog, host-portability matrix, and snapshot manifests. A downstream consumer of the kernel compiles them, sees them in the public API, and inherits their churn: every inventory or receipt change is a `ratcore` source change, which in turn stales the `pure-core` host-portability cells.

The verification side has the same shape problem. `tools/` holds 55 shell scripts; `tools/check-workspace.sh` alone is 70,653 bytes and dispatches 50 named checks plus `all`. Two more boundary rails live at `subwayrat/check-application-runtime-boundaries.sh` and `meteorite/check-command-model-boundaries.sh`. Receipts, diagnostics, and fail-closed behavior are re-implemented per script in Bash, and the Rust policy they call is reached through `ratcore/examples/host_portability_inventory.rs` and `host_portability_matrix.rs`.

## What Changes

- Add an internal library crate `rats-verify` (`crates/rats-verify`, `publish = false`) that owns the workspace-governance policy now in Ratcore: host portability, renderer parity and target policy, Ratatui integration coverage, showcase fixtures, Arlan Vault port catalog, snapshot docs, and the evidence-bundle builders of `interaction_replay` and `subwayrat_web_renderer`.
- Move those modules by clean cutover: no re-export, alias, or deprecated path stays in Ratcore. Every consumer (`iced-showcase`, `met-showcase`, `rat-showcase`, `rat-performance-evidence`, tools, docs) is updated in the same change.
- Keep runtime contracts that public libraries consume out of `rats-verify`. `rat-ratzilla` uses `subwayrat_web_renderer` input and mount-plan types (`WebInputOutcome`, `EmbeddedRatzillaMountPlan`, `WebGridBounds`); `iced-widgets` uses `interaction_replay::blake3_hex`. Each such item stays in Ratcore or moves into its consuming library, decided per item.
- Add a binary crate `xtask` (package `rats-xtask`, `publish = false`) and a `[alias] xtask = "run --package rats-xtask --"` entry in `.cargo/config.toml`, exposing `cargo xtask check|bless|matrix|hygiene|list`.
- Port every `tools/check-workspace.sh` check, every `tools/check-*.sh` and `tools/run-*.sh` rail, `tools/host-portability-source-hash.sh`, `tools/render-backend-neutral-input-inventory.sh`, and both crate-local boundary scripts to typed xtask subcommands with identical receipt fields, then delete each script once its subcommand proves parity.
- Add a Ratcore kernel-boundary rail: no dependency on `rats-verify`, `xtask`, Ratatui, Crossterm, Dioxus, Iced, or any `met-*`/`rat-*`/`iced-*` package, and no ambient `std::fs`, `std::env`, `std::process`, `std::net`, `std::time::Instant`, or `std::time::SystemTime`. Record (but do not yet perform) `no_std` + `alloc` readiness.
- Author MODIFIED deltas, before archive, for accepted requirements whose wording names Ratcore as owner of moved policy (`renderer-target-policy`, `renderer-parity-matrix`, `ratatui-integration`, `arlan-vault-port-catalog`, `subwayrat-web-renderer`, `host-portability-evidence`, `deterministic-simulation-hooks`).

## Out of Scope

- Converting Ratcore to `#![no_std]`. This change only removes blockers and reports readiness.
- Changing any policy rule, matrix cell, scope, fixture, receipt grade, or evidence role. Moved code must produce byte-identical generated views.
- Moving `ratcore::deterministic_simulation` or the replay runner of `ratcore::interaction_replay`; `build-rats-sim-deterministic-harness` owns that.
- Retiring `tools/build-mobile-*.sh` packaging scripts; xtask invokes them unchanged.
- CI or `kiln-fleet` receipt automation; `automate-portability-ci-and-unblock-iced-upstream` owns that.
- Publishing any crate.

## Impact

- **Files**: `ratcore/src/lib.rs` and the moved module trees; new `crates/rats-verify/` and `xtask/`; root `Cargo.toml` members; `.cargo/config.toml` alias; `ratcore/examples/host_portability_*.rs` (moved into xtask); consumers in `iced/crates/iced-showcase`, `meteorite/crates/met-showcase`, `subwayrat/crates/rat-showcase`, `subwayrat/crates/rat-performance-evidence`, `subwayrat/crates/rat-ratzilla`, `iced/crates/iced-widgets`; `tools/*.sh`; `.github/workflows/host-portability.yml`; `docs/workspace-validation.md`, `docs/host-portability.md`, `docs/package-inventory.tsv`, `AGENTS.md`.
- **Dependencies**: `rats-verify` depends on `ratcore` and `blake3`; `rats-xtask` depends on `rats-verify`. Neither is a dependency of any `public-library` package. Ratcore's own dependency set (`blake3`) is unchanged or shrinks.
- **Evidence**: moving source changes the `pure-core` source hash, so `pure-core` receipts become stale and are reported stale, never relabeled. Receipt command identities change from script paths to xtask invocations; the profile hash change is recorded, not hidden.
- **Testing**: byte-identical generated-view comparison before and after the move, the existing Ratcore and moved-module test suites, xtask parity tests against each retired script's receipt, negative probes for each boundary rail, `cargo xtask check ratcore`, and Cairn gates.
