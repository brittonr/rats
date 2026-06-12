## Phase 1: Parity baseline

- [x] [serial] r[showcase_fixtures.parity_baseline] Define the cross-renderer fixture parity baseline fields and deterministic ordering.
- [x] [parallel] r[showcase_fixtures.parity_baseline.scenario] Add positive baseline rows for representative shared Subwayrat and Meteorite fixtures.
- [x] [parallel] r[showcase_fixtures.parity_diagnostics] Add negative validation for duplicate rows, missing renderer labels, rejected fixture IDs, stale coverage data, and unsupported renderers without reasons.

## Phase 2: Docs and snapshot evidence gate

- [x] [serial] r[snapshot_docs.parity_manifest_gate] Validate that every supported baseline row has generated documentation and snapshot manifest evidence.
- [x] [parallel] r[snapshot_docs.parity_manifest_gate.scenario] Add positive validation for baseline fixtures with complete TUI and Meteorite evidence.
- [x] [parallel] r[snapshot_docs.parity_manifest_gate] Add negative validation for missing component pages, missing artifacts, stale BLAKE3 hashes, and unsupported renderer labels.

## Phase 3: Maintainer output

- [x] [serial] r[showcase_fixtures.parity_baseline] Publish the parity matrix in maintainer-facing docs or generated output.
