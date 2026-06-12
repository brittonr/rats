## Context

The root validation wrapper intentionally uses subproject devshells because host Cargo may be unavailable and the unified workspace has no root devshell. The `ratcore` devshell provides the right Rust toolchain for `rat-showcase`, but also exports `RUSTC_WRAPPER=/nix/store/.../cargo-rustc-sccache-wrapper`. In a fresh or partially populated target directory, that wrapper can fail to hash dependency artifacts, print `sccache: encountered fatal error`, and leave Cargo with `extern location ... does not exist` diagnostics even when Cargo reports a zero exit.

Manual reproduction showed that running the same check inside the devshell with `env RUSTC_WRAPPER= CARGO_TARGET_DIR=... cargo check -p rat-showcase` rebuilds the missing local `rat-*` artifacts and exits cleanly.

## Decisions

### 1. Disable inherited rustc wrappers only at the validation shell boundary

**Choice:** Keep using the selected Nix devshell, but invoke Cargo through `env CARGO_TARGET_DIR=... RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER= cargo ...` inside `nix develop`.

**Rationale:** The devshell still owns the compiler, linker, and Cargo version. Clearing wrapper variables at the final command boundary avoids the broken sccache artifact path without rewriting flakes or removing caching from unrelated developer workflows.

### 2. Use a wrapper-free validation target directory

**Choice:** Move focused validation artifacts under `target/workspace-validation/no-rustc-wrapper`.

**Rationale:** Existing `target/workspace-validation` directories may already contain stale build-script output or dependency metadata produced by the failing wrapper. A wrapper-free target path lets the fixed command recover without requiring a manual cleanup step.

### 3. Preserve explicit diagnostic scanning

**Choice:** Leave the `extern location ... does not exist` scan in place.

**Rationale:** Cargo returned success despite diagnostics in the failing path. The validation wrapper should continue treating that class of output as a failed check if it appears again.

### 4. Update docs from blocker to behavior

**Choice:** Replace the documented current blocker with an explanation that the wrapper isolates checks from inherited rustc wrappers.

**Rationale:** The validation command should now be the reliable path. Keeping stale blocker text would hide the fix and mislead maintainers.

## Risks / Trade-offs

- Disabling `RUSTC_WRAPPER` makes these focused validation runs less cacheable. The checks are package-scoped and correctness is more important than cache hits.
- A future devshell may rely on a rustc wrapper for required behavior. If that happens, validation should make the wrapper configurable explicitly rather than inheriting ambient state.
