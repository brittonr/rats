## Phase 1: Snapshot manifest

- [x] [serial] r[snapshot_docs.manifest] Define snapshot manifest entries for fixture ID, renderer, artifact path, BLAKE3 hash, dimensions, and generation metadata.
- [x] [serial] r[snapshot_docs.validation] Implement validation for missing fixtures, stale hashes, unsupported renderers, and malformed manifests.
- [x] [parallel] r[snapshot_docs.manifest.scenario] Add positive manifest fixtures for TUI and Meteorite examples.
- [x] [parallel] r[snapshot_docs.validation.scenario] Add negative fixtures for missing artifacts, stale hashes, duplicate IDs, and unsupported renderer labels.

## Phase 2: Docs generation

- [x] [serial] r[snapshot_docs.generator] Build a generator that emits component pages from fixture metadata, rendered artifacts, state tables, controls, edge cases, and code snippets.
- [x] [serial] r[snapshot_docs.rat_typst] Integrate `rat-typst` terminal snapshots as a TUI renderer source.
- [x] [parallel] r[snapshot_docs.generator.scenario] Add positive generation tests for representative component pages.
- [x] [parallel] r[snapshot_docs.validation.scenario] Add negative generation tests for missing snippets, missing fixtures, and changed output hashes.

## Phase 3: Publication docs

- [x] [serial] r[snapshot_docs.publication] Document how maintainers regenerate, review, and verify visual snapshot docs.

## Drain Resolution

Resolved by approving `docs/generated/components/` for generated pages, adapter-provided artifacts with BLAKE3 manifests, `subwayrat-typst` as the TUI renderer label, and DOM/CSS evidence as the first Meteorite web renderer label until browser rendering is separately approved.
