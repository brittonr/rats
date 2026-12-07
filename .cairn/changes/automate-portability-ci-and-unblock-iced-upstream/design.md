## Context

- Receipts bind schema, profile, exact target, runner target, grade, direct/cross method, state, source revision/hash, profile hash, command identity/hash, toolchain, freshness, diagnostic code, non-claims, and a BLAKE3 binding hash. The bounded source-content hash is authoritative for freshness.
- `.github/workflows/host-portability.yml` already uploads `portability-*` artifacts and its `aggregate` job validates them fail-closed, but nothing writes them back.
- `split-ratcore-governance-into-xtask` gives `cargo xtask matrix` and `bless` and moves the policy into `rats-verify`.
- `tools/check-iced-boundaries.sh` (an xtask check after the split) pins `EXPECTED_ICED_GIT`, `EXPECTED_ICED_REV`, and `EXPECTED_ICED_FEATURES` for the root workspace only.

## Decisions

### 1. Receipts are produced by runners and ingested by a bot

**Choice:** On every push to `main`, nightly, and on dispatch, each job runs `cargo xtask matrix run` for its exact target and uploads receipts. `cargo xtask matrix ingest` re-validates every receipt (method `Direct`, runner target equal to exact target, source hash equal to the commit's bounded source hash, profile and command hashes current) and commits only `docs/generated/host-portability-matrix/` changes with a receipt-only commit. A receipt failing any check is dropped and the cell keeps its previous state, reported stale or missing.

**Rationale:** Freshness then tracks `main` automatically, while the validation rules stay exactly the ones in `rats-verify`. The receipt-only commit already has a defined provenance rule (source hash authoritative; Git object ID may precede a receipt-only commit).

### 2. Fleet runners cover what hosted runners cannot

**Choice:** `kiln-fleet` self-hosted runners provide the `wasm32-unknown-unknown` compile grades with the pinned toolchain's WASM target, the exact-Chromium mounted grades, and the Linux Wayland compositor smoke. Each runner advertises one exact target and grade set; a job that lands on a runner lacking a capability emits `blocked`.

**Rationale:** These are exactly the stale cells' missing prerequisites. Exact-target labels prevent a fleet host from satisfying a different target.

### 3. Validity and freshness are separate results

**Choice:** `cargo xtask matrix check` fails on any policy, schema, binding, or relabel error and reports stale and missing counts as data. `--require-fresh <profile>` fails unless every declared cell of that profile is `Supported` at the current source hash; release and publication gates use it.

**Rationale:** A local developer edit always stales receipts; failing every local check on that would train people to ignore the rail. Release gates still require freshness.

### 4. Goldens are blessed per exact target

**Choice:** Semantic and replay goldens are target-independent and refreshed by `cargo xtask bless`; visual goldens (for example `iced-visual`) are refreshed only by `bless` on a runner whose exact target matches the artifact binding. CI runs `bless --check` and fails on drift.

**Rationale:** Keeps the existing role separation and exact-target binding of visual capture.

### 5. Audit the fork before choosing a path

**Choice:** Produce `docs/iced-fork-delta.md` listing every commit between the upstream merge base and `12964902550c35bd984d7628d646cd8190a92af6`, its files, purpose, and status (`upstream`, `upstreamable`, `rats-local`). Then choose: (a) track an upstream `iced-rs/iced` release or commit once all `upstreamable` commits land, or (b) keep upstream Iced for `iced-widgets` and move `rats-local` Android glue into a Rats-owned platform crate consumed only by Android shells. The exact-pin rule and five-step upgrade procedure stay.

**Rationale:** The choice depends on facts the repository does not yet record; an audit makes the decision evidence-based and reversible.

### 6. One Iced pin everywhere

**Choice:** The Iced boundary check compares the Iced source and revision in the root `Cargo.toml`, `mobile/folio/app/Cargo.toml`, and `mobile/iced-showcase-mobile/Cargo.toml` and fails on any difference.

**Rationale:** Today the three agree by convention only; a drift would silently split visual and behavioral evidence.

### 7. AccessKit boundary before AccessKit code

**Choice:** Document that native accessibility for Iced may be claimed only when (1) the pinned Iced exposes an accessibility API backed by `accesskit` upstream, (2) `iced-widgets` maps validated Ratcore `SemanticSnapshot` nodes to that API by stable identity without recomputing role, name, state, relation, or action, (3) each exact target has an assistive-technology receipt (for example AT-SPI on Linux, TalkBack on Android), and (4) a separate Cairn adopts it. No fork-only accessibility patch is accepted.

**Rationale:** Prevents the semantic projection from being relabeled as native accessibility and prevents a second fork for accessibility.

## Authority Boundaries

- `rats-verify` remains the only validator of receipts; CI and `kiln-fleet` only execute and transport.
- The CI bot may write only `docs/generated/host-portability-matrix/` in receipt-only commits.
- Upstream Iced owns Iced; Rats owns only adapters and, if chosen, Android platform glue.

## Non-Claims

- No support claim for any cell without a fresh matching direct receipt.
- No native accessibility claim.
- No claim that upstream will accept the fork's patches; the decision record covers both outcomes.

## Failure and Rollback

- If ingest commits a wrong receipt, revert the receipt-only commit; the previous state returns and the next run re-ingests.
- If a fleet runner is unavailable, its cells stay stale or missing and the run reports `blocked`; nothing is skipped as success.
- If an Iced pin change fails any Iced rail or smoke, the pin change reverts as a unit with its regenerated artifacts.
