## Phase 1: Snapshot manifest

- [ ] [serial] r[snapshot_docs.manifest] Define snapshot manifest entries for fixture ID, renderer, artifact path, BLAKE3 hash, dimensions, and generation metadata.
- [ ] [serial] r[snapshot_docs.validation] Implement validation for missing fixtures, stale hashes, unsupported renderers, and malformed manifests.
- [ ] [parallel] r[snapshot_docs.manifest.scenario] Add positive manifest fixtures for TUI and Meteorite examples.
- [ ] [parallel] r[snapshot_docs.validation.scenario] Add negative fixtures for missing artifacts, stale hashes, duplicate IDs, and unsupported renderer labels.

## Phase 2: Docs generation

- [ ] [serial] r[snapshot_docs.generator] Build a generator that emits component pages from fixture metadata, rendered artifacts, state tables, controls, edge cases, and code snippets.
- [ ] [serial] r[snapshot_docs.rat_typst] Integrate `rat-typst` terminal snapshots as a TUI renderer source.
- [ ] [parallel] r[snapshot_docs.generator.scenario] Add positive generation tests for representative component pages.
- [ ] [parallel] r[snapshot_docs.validation.scenario] Add negative generation tests for missing snippets, missing fixtures, and changed output hashes.

## Phase 3: Publication docs

- [ ] [serial] r[snapshot_docs.publication] Document how maintainers regenerate, review, and verify visual snapshot docs.

## Drain Blocker

Blocked pending documentation artifact policy decisions. Next best step: approve generated docs output paths, snapshot artifact storage, manifest review policy, and whether Meteorite/web snapshots require a browser-backed renderer or start as DOM/CSS evidence only.
