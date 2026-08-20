## Phase 1: Evidence shape

- [x] [serial] r[workspace_validation.modularity_boundary_profile] Define the modularity boundary validation profile with required evidence fields for changed modules, pure cores, imperative shells, tests, public API stability, and focused commands.
- [x] [serial] r[workspace_validation.module_hotspot_inventory] Publish a hotspot inventory for large or mixed-responsibility modules with owner, recommended seam, validation scope, and next action.
- [x] [parallel] r[workspace_validation.functional_core_shell_evidence] Document dependency-direction checks that distinguish pure core modules from renderer/I/O shell modules.

## Phase 2: Tests and optional automation

- [x] [serial] r[workspace_validation.modularity_negative_checks] Require positive and negative tests for extracted reducers, layout helpers, routers, adapters, shared contracts, and invalid/malformed boundary inputs.
- [x] [parallel] r[workspace_validation.modularity_boundary_profile.scenario] Add the profile to `tools/check-workspace.sh` help or documentation, and automate only stable focused commands.
- [x] [parallel] r[workspace_validation.functional_core_shell_evidence.scenario] Add or record static dependency checks for selected pure modules touched by the modularity refactors.

## Phase 3: Verification

- [x] [serial] r[workspace_validation.module_hotspot_inventory.scenario] Verify the hotspot inventory classifies size, mixed responsibility, current tests, recommended seam, blocker, and next action without treating size alone as a defect.
- [x] [parallel] r[workspace_validation.modularity_negative_checks.scenario] Verify at least one modularity refactor records invalid-route, malformed-model, impossible-geometry, or missing-adapter negative coverage.
- [x] [serial] [depends:verification] Run focused workspace validation and Cairn validation/gates for `add-modularity-boundary-validation`.
