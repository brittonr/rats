## Context

`ratcore/src/lib.rs` wires 40-odd public modules through private `#[path]` cores. Measured with `find ratcore/src -name '*.rs' | xargs cat | wc -l`, Ratcore is ~95k lines in 403 files. The governance subset listed in the proposal is ~30k lines and is consumed almost entirely by applications, evidence harnesses, tools, and docs:

- `renderer_target_policy`, `showcase_fixtures`, `snapshot_docs`: `iced-showcase` (`evidence.rs`, `fixtures.rs`, `replay.rs`, `visual.rs`) and `met-showcase`.
- `arlan_vault`: `met-showcase/src/arlan_vault.rs`, `rat-showcase/src/arlan_vault.rs`.
- `renderer_parity`: `met-showcase/src/ratzilla_embed.rs`.
- `host_portability`: only `ratcore/examples/host_portability_inventory.rs` and `host_portability_matrix.rs`, run by `tools/check-host-portability*.sh`.
- `subwayrat_web_renderer`: `rat-ratzilla` (a `public-library`) consumes runtime types from it; `met-showcase` consumes evidence.
- `interaction_replay`: `iced-widgets` (a `public-library`) uses `blake3_hex`; showcases and `rat-performance-evidence` use replay targets and evidence builders.

`tools/check-workspace.sh` declares `SUPPORTED_CHECKS` with 50 named checks plus `all`, each emitting a receipt through `emit_receipt <check> <phase> <command_text> <status> <diagnostic>`. The host-portability receipts bind command identity and a profile hash, so the command change is itself evidence-visible.

## Decisions

### 1. Two crates: a governance library and a CLI

**Choice:** `crates/rats-verify` is a library holding moved policy modules with their tests. `xtask/` (package `rats-xtask`) is the only binary; it parses arguments, spawns Cargo and external tools, reads and writes files, and emits receipts.

**Rationale:** Showcases need the policy as a library without pulling a CLI, process spawning, or filesystem effects. Keeping effects in the binary preserves the functional-core/imperative-shell split already required for Ratcore.

### 2. Clean cutover, no compatibility re-exports

**Choice:** Each moved module leaves Ratcore in the same commit that updates every caller. Ratcore gains no `pub use rats_verify::*` and `rats-verify` gains no alias named after the old path.

**Rationale:** A re-export would keep the governance surface in the published kernel and invert the dependency direction.

### 3. Runtime contracts are classified per item, not per module

**Choice:** Before each move, every public item of `subwayrat_web_renderer` and `interaction_replay` is classified as kernel contract (used by a `public-library` at runtime), library-local (used by exactly one library), or evidence (used only by applications, fixtures, tools, docs). Kernel contracts stay in Ratcore; library-local items move into that library; evidence items move to `rats-verify`. The classification table is checked in under `docs/workspace-validation.md`.

**Rationale:** `rat-ratzilla` must not depend on `rats-verify`, and a blanket module move would force that dependency.

### 3a. Fixture schema, renderer vocabulary, and Vault catalog are runtime contracts

**Choice:** `showcase_fixtures` keeps only its renderer-neutral fixture schema and built-in catalog in Ratcore; fixture validation, parity summaries, and edge-case catalog policy move to `rats-verify`. `showcase_renderers` stays in Ratcore as the shared renderer identity and scope vocabulary. `arlan_vault` keeps the port catalog in Ratcore because the public built-in fixture catalog derives its 39 Vault fixtures from it. `showcase_fixtures`, `showcase_renderers`, and `arlan_vault` are absent from the governance-eviction probe's forbidden list, and the hygiene rail proves a re-added forbidden module fails while the retained contracts pass.

**Rationale:** `rat-ratzilla` is a `public-library` that imports `ratcore::showcase_fixtures` navigation rows and built-in fixture data at runtime, and every showcase reads the same fixture and Vault data. Moving those items to `rats-verify` would force the forbidden `rat-ratzilla -> rats-verify` edge or create a new public fixture crate outside this change. The split therefore keeps the data and vocabulary with the kernel and evicts the governance policy that validates and summarizes them. `cc4c07c` records the initial split; `68984aa` removed the public `rats_verify::renderer_target_policy` alias.

### 4. Dependency direction is enforced, not documented

**Choice:** `cargo xtask hygiene` reads `cargo metadata` and fails if `ratcore` depends on anything but its declared pure dependencies, if any package with inventory role `public-library` depends on `rats-verify` or `rats-xtask`, or if `rats-verify` depends on a renderer, terminal, browser, or Iced crate.

**Rationale:** The repository's existing boundary rails are text scans; this rule is a graph property and must be checked on the graph.

### 5. xtask ports checks one-for-one, then deletes the script

**Choice:** `cargo xtask check <name>` exists for every name in `SUPPORTED_CHECKS`, with the same receipt columns. A script is deleted only after a parity test shows identical receipt fields (excluding the command identity) for its pass case and its named negative probes. `cargo xtask check all` replaces `tools/check-workspace.sh all`. `tools/build-mobile-*.sh` stay as invoked packaging steps.

**Rationale:** A big-bang rewrite would lose the negative probes encoded in 70 KB of Bash. Per-check parity keeps each fail-closed behavior provable.

### 6. Fail closed on missing capability

**Choice:** A missing tool, target, browser, display, PTY, private dependency, or toolchain yields `blocked` with a stable diagnostic code and a nonzero exit; xtask has no skip-as-success path. xtask never runs `cargo test --workspace`, root `cargo fmt --check`, or workspace-wide clippy; checks are package-scoped as `docs/elm-refactor-ledger.md` requires.

**Rationale:** Matches `docs/host-portability.md`: missing capability is blocked or failed, never a successful skip.

### 7. `bless` regenerates views; it never mints receipts

**Choice:** `cargo xtask bless [<view>]` regenerates checked generated views under `docs/generated/` from policy code, and `bless --check` fails on drift. Host-portability receipts are written only by `cargo xtask matrix run` from a direct execution on the matching runner.

**Rationale:** Regenerating a receipt without running its grade would be fabrication under the evidence policy.

### 8. Kernel ambient-effect rail and `no_std` readiness report

**Choice:** The hygiene rail rejects `std::fs`, `std::env`, `std::process`, `std::net`, `std::time::Instant`, and `std::time::SystemTime` in `ratcore/src`, and emits a readiness report listing remaining `std`-only items (`HashMap`, `String` formatting paths) that block `#![no_std]` + `alloc`.

**Rationale:** After eviction the kernel should be pure; the report makes `no_std` a measured follow-up instead of a claim.

## Authority Boundaries

- Ratcore owns renderer-neutral headless state, reducers, projections, diagnostics, and identities only.
- `rats-verify` owns this repository's inventories, scopes, matrices, fixture catalogs, and manifests. It is never published and never a dependency of a reusable library.
- `rats-xtask` owns process execution, filesystem writes, and receipts. It does not decide policy; it calls `rats-verify`.
- Downstream applications remain consumers; nothing in this change gives xtask authority over downstream state.

## Non-Claims

- No `no_std` support claim, no MSRV change, no publication.
- No new host-portability, renderer, or visual evidence; receipts staled by the move stay stale until a direct rerun.
- xtask parity with a retired script is evidence about that check only, not about workspace correctness.

## Failure and Rollback

- If a generated view differs after a move, the move is reverted; policy changes are not allowed to ride along.
- If a parity test fails, the script stays and the xtask check remains unlisted from `all`.
- If a public library turns out to need an evidence item, the item is reclassified as a kernel or library-local contract rather than adding a `rats-verify` dependency.
- Each module move is an independent commit, so any one can be reverted without touching the others.
