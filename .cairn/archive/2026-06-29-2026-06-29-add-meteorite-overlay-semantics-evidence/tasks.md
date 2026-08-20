## Phase 1: Cairn and baseline

- [x] [serial] r[chrome_primitives.meteorite_overlay_semantics] Create the Cairn change package and define the overlay semantics evidence requirement.
- [x] [serial] [depends:verification] Run the pre-change ratcore baseline with `./tools/check-workspace.sh ratcore`.

## Phase 2: Pure evidence and documentation

- [x] [serial] r[chrome_primitives.meteorite_overlay_semantics.validation] Add a pure Ratcore validator for Meteorite overlay semantics evidence.
- [x] [parallel] r[chrome_primitives.meteorite_overlay_semantics.validation] Add positive and negative tests for shared chrome, web-native, renderer-owned, missing-field, invalid-kind, and duplicate-ID cases.
- [x] [serial] r[chrome_primitives.meteorite_overlay_semantics] Publish the Meteorite overlay semantics matrix with owners, roles, reasons, evidence, and next actions.
- [x] [serial] r[renderer_parity_matrix.overlay_semantics_evidence] Update the renderer parity row to cite the Meteorite overlay evidence and distinguish semantic parity from identical rendering.

## Phase 3: Validation and sync

- [x] [serial] [depends:verification] Run focused post-change ratcore and docs/parity checks.
- [x] [serial] r[chrome_primitives.meteorite_overlay_semantics] Sync accepted Cairn specs and archive the change when validation passes.

## Validation notes

- Pre-change baseline: `./tools/check-workspace.sh ratcore` passed.
- Post-change focused checks passed: `./tools/check-workspace.sh ratcore`; `./tools/check-workspace.sh met-showcase`; `./tools/check-workspace.sh hygiene`; `./tools/check-workspace.sh quality`.
- Cairn CLI validation/gates were blocked because no `cairn` binary was available on PATH in this checkout; local structure and requirement-ID checks confirmed proposal/design/tasks/spec deltas and synced accepted spec IDs.
