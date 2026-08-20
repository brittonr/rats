## Phase 1: Root validation entrypoint

- [x] [serial] r[workspace_validation.root_entrypoint] Add a root-owned validation entrypoint or devshell for package-scoped checks.
- [x] [parallel] r[workspace_validation.root_entrypoint.scenario] Add documentation for the canonical root validation commands.
- [x] [parallel] r[workspace_validation.root_entrypoint_diagnostics] Ensure missing toolchain or package-check failures produce explicit diagnostics.

## Phase 2: Showcase check stabilization

- [x] [serial] r[workspace_validation.showcase_checks] Diagnose the root `rat-showcase` missing extern-location path and stabilize or document the reliable check path.
- [x] [parallel] r[workspace_validation.showcase_checks.scenario] Run focused checks for `ratcore`, `rat-showcase`, and `met-showcase` through the root validation entrypoint where possible.

## Phase 3: Archive

- [x] [serial] r[workspace_validation.root_entrypoint] Sync accepted spec updates and archive the change after validation evidence is captured.
