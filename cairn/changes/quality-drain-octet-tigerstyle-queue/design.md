## Context

The unified workspace already denies Octet findings during `cargo-octet` runs and records validation expectations in `docs/workspace-validation.md`. Recent commits show a useful pattern: drain one crate at a time, keep package checks focused, and avoid unrelated workspace churn. This change turns that pattern into a documented, evidence-backed queue.

## Decisions

### 1. Drain one package at a time

**Choice:** Treat each quality drain as a package-scoped slice with a captured baseline and a focused post-change command.

**Rationale:** The workspace is large and root formatting has known pre-existing diffs. Package slices reduce unrelated noise and make regressions easier to diagnose.

### 2. Fix design issues before suppressing lints

**Choice:** Resolve findings by extracting pure cores, naming constants, tightening control flow, and adding tests before considering scoped exemptions.

**Rationale:** Octet and TigerStyle findings should improve maintainability, not become a suppression exercise.

### 3. Require positive and negative tests for changed behavior

**Choice:** Every drain that changes logic must add or update happy-path and failure-path tests for the extracted core behavior.

**Rationale:** Quality cleanup can accidentally change behavior. Test pairs make the intended invariants explicit and keep shells thin.

### 4. Record remaining blockers explicitly

**Choice:** If a package cannot be fully drained in one slice, document the exact blocker, command, diagnostic class, and next package owner in the validation notes.

**Rationale:** A visible queue prevents future agents from rediscovering the same failure without context.

## Risks / Trade-offs

- Per-package drains may leave root-wide quality checks incomplete until the queue is finished. The evidence ledger should make that state explicit.
- Some findings may require API-preserving refactors across crates. Those should become separate Cairn changes rather than hidden work inside a lint drain.
