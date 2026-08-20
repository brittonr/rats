## Phase 1: Baseline and model mapping

- [x] [serial] r[docking_layout.shared_core_convergence.scenario] Capture current `met-docking` operation, renderer, preset, and persistence test evidence as the baseline.
- [x] [serial] r[docking_layout.shared_core_convergence] Map Meteorite docking concepts to existing `ratcore` arrangement concepts and identify required shared model additions.
- [x] [parallel] r[docking_layout.legacy_layout_migration] Inventory supported presets and persisted layout schema cases that must survive convergence.

## Phase 2: Shared core and adapters

- [x] [serial] r[docking_layout.shared_core_convergence] Implement pure shared docking transforms and diagnostics in `ratcore` with positive and negative operation tests.
- [x] [serial] r[docking_layout.adapter_parity_evidence] Adapt Meteorite and the first Subwayrat workspace surface to shared logical intents while preserving renderer-owned hit-testing and visuals.
- [x] [parallel] r[docking_layout.legacy_layout_migration.scenario] Add migration or fallback tests for supported presets, malformed persisted layouts, duplicate IDs, and unsupported schema versions.

## Phase 3: Verification and archive

- [x] [serial] r[docking_layout.adapter_parity_evidence.scenario] Verify equivalent web and TUI adapter intents produce equivalent shared logical layouts.
- [x] [parallel] r[docking_layout.shared_core_convergence.scenario] Run focused `ratcore`, `met-docking`, and selected Subwayrat package checks.
- [x] [serial] r[docking_layout.shared_core_convergence] Sync accepted spec updates, archive the change, and commit the completed work.
