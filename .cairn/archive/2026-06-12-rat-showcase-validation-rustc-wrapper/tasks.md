## Phase 1: Baseline and implementation

- [x] [serial] r[workspace_validation.rustc_wrapper_isolation.scenario] Capture the current `rat-showcase` validation failure and identify the inherited rustc wrapper as the source.
- [x] [serial] r[workspace_validation.rustc_wrapper_isolation] Disable inherited rustc wrappers for root validation Cargo invocations.
- [x] [parallel] r[workspace_validation.rustc_wrapper_isolation] Update validation docs and README notes to describe the reliable `rat-showcase` path.

## Phase 2: Verification and archive

- [x] [serial] r[workspace_validation.rustc_wrapper_isolation.scenario] Verify `./tools/check-workspace.sh rat-showcase` passes.
- [x] [parallel] r[workspace_validation.rustc_wrapper_isolation.scenario] Verify the existing focused `ratcore` and `met-showcase` wrapper checks still pass.
- [x] [serial] r[workspace_validation.rustc_wrapper_isolation] Sync accepted spec updates, archive the change, and commit the completed work.
