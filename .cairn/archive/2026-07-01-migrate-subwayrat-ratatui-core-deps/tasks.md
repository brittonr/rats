## Phase 1: Dependency audit

- [x] [serial] r[ratatui_integration.core_dependency_boundary] Inventory each Subwayrat crate that depends on top-level `ratatui` and classify it as core-only, widgets-only, full-ratatui, backend-adapter, or app-shell.
- [x] [parallel] r[ratatui_integration.core_dependency_boundary.scenario] Record positive examples where a reusable crate can depend on `ratatui-core` or `ratatui-widgets` without changing public behavior.
- [x] [parallel] r[ratatui_integration.core_dependency_boundary.validation] Record negative examples where backend or init usage requires top-level `ratatui` or explicit `crossterm` ownership.

## Phase 2: Manifest and import migration

- [x] [serial] r[ratatui_integration.core_dependency_boundary] Migrate one reusable crate slice at a time from top-level `ratatui` to narrower Ratatui crates where the audit permits it.
- [x] [parallel] r[ratatui_integration.core_dependency_boundary.scenario] Preserve public re-exports, widget render behavior, and showcase usage for migrated crates.
- [x] [parallel] r[ratatui_integration.core_dependency_boundary.validation] Add or update dependency-direction checks that reject backend feature leaks in reusable crates.

## Phase 3: Validation

- [x] [serial] [depends:verification] Run focused package checks for migrated crates, Ratzilla wasm checks for web-consumed crates, docs evidence updates, local Cairn structure checks, and Cairn validation/gates when the CLI is available.
