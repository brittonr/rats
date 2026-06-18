## Phase 1: Define the matrix

- [x] [serial] r[renderer_parity_matrix.schema] Inventory accepted Cairn specs, workspace crates, showcase surfaces, and known renderer-specific features for initial matrix rows.
- [x] [serial] r[renderer_parity_matrix.schema] Define the row fields, status vocabulary, evidence link rules, unsupported reason rules, and next-action semantics.
- [x] [parallel] r[renderer_parity_matrix.validation] Identify malformed matrix cases that must fail deterministically.

## Phase 2: Publish and validate

- [x] [serial] r[renderer_parity_matrix.publication] Add `docs/renderer-parity-matrix.md` with representative rows for shared, Subwayrat-only, Meteorite-only, missing, and intentionally divergent features.
- [x] [parallel] r[renderer_parity_matrix.validation] Add validation coverage with positive complete/shared rows and negative duplicate, missing-evidence, unknown-status, and missing-reason rows.
- [x] [parallel] r[renderer_parity_matrix.schema] Link the matrix from README or validation notes where maintainers choose next work.

## Phase 3: Verify and archive

- [x] [serial] r[renderer_parity_matrix.validation.scenario] Run focused validation for the matrix data and malformed fixtures.
- [x] [parallel] r[renderer_parity_matrix.publication.scenario] Confirm the published matrix names evidence and next actions for visible gaps.
- [x] [serial] r[renderer_parity_matrix.schema.scenario] Validate Cairn artifacts, sync accepted spec updates, and archive the change.
