## Phase 1: Audit and compatibility baseline

- [ ] [serial] r[virtualized_collections.source_adoption] Record pinned Flutter sliver and Qt model/view revisions or documentation snapshots, licenses, adapted concepts, rejected coupling, and attribution obligations.
- [ ] [parallel] r[virtualized_collections.source_adoption.scenario] Verify immutable provenance and notices for copied regions or identify the materialization algorithms as independently developed Rats behavior.
- [ ] [serial] r[virtualized_collections.inventory] Inventory viewport, visible-range, measurement, ordering, anchor, selection, and dynamic-update behavior in Ratcore, table, tree, spreadsheet, fuzzy/palette, and renderer adapters.
- [ ] [parallel] r[virtualized_collections.inventory.scenario] Classify uniform reusable behavior, variable-measurement candidates, domain-owned ordering, renderer-owned measurement/scrolling, and unsupported cases with evidence.
- [ ] [parallel] r[virtualized_collections.compatibility] Capture existing uniform viewport outputs and table/tree fixture/replay hashes before implementation.

## Phase 2: Pure projection core

- [ ] [serial] r[virtualized_collections.snapshot] Add immutable generation-checked ordered identity snapshots and checked domain-to-projection identity mappings without one interchangeable global item ID.
- [ ] [parallel] r[virtualized_collections.snapshot.scenario] Test valid complete/insert/remove/move/reset snapshots and duplicate, ambiguous, stale, unknown, and invalid repair cases.
- [ ] [serial] r[virtualized_collections.measurements] Add uniform/variable measurement inputs, positive estimates, viewport constraints, bounded overscan, generations, limits, and validation.
- [ ] [parallel] r[virtualized_collections.measurements.scenario] Test sparse/complete measurements and reject zero, negative, NaN/infinite, overflow, duplicate, unknown-item, stale-generation, and excessive requests.
- [ ] [serial] r[virtualized_collections.materialization] Compute visible/overscan identity windows, logical offsets/extents, before/after estimates, anchor state, and scroll requests/corrections without rendered children.
- [ ] [parallel] r[virtualized_collections.materialization.scenario] Test empty, edge, uniform, variable, large sparse, exact boundary, overscan, scroll-to-item, and estimate-to-measurement correction cases.
- [ ] [serial] r[virtualized_collections.identity_state] Preserve or repair anchor, active item, and selection by stable identity across accepted snapshot changes.
- [ ] [parallel] r[virtualized_collections.identity_state.scenario] Test insert, delete, reorder, filter-result replacement, tree expansion/collapse, missing anchor, disabled active item, and all-items-removed policy.

## Phase 3: Table/tree pilots and semantics

- [ ] [serial] r[virtualized_collections.table_pilot] Adapt a flat table path in Subwayrat and Meteorite to shared identity/materialization plans while leaving data cells, measurement, and physical scroll renderer-owned.
- [ ] [parallel] r[virtualized_collections.table_pilot.scenario] Compare active/selected IDs, requested rows, correction, disabled state, and diagnostics under reorder/removal and differing renderer measurements.
- [ ] [serial] r[virtualized_collections.tree_pilot] Adapt existing flattened tree order to shared materialization, anchor repair, and semantic collection metadata.
- [ ] [parallel] r[virtualized_collections.tree_pilot.scenario] Test expansion/collapse, level/position/set-size, large collapsed branches, removed active nodes, and offscreen semantic support policy.
- [ ] [serial] r[virtualized_collections.evidence] Add deterministic normalized projection/replay artifacts and capability rows distinct from pixel/cell viewport snapshots.
- [ ] [parallel] r[virtualized_collections.evidence.scenario] Reject stale generations/hashes, exact-window parity claims across unlike measurements, and renderer adapters that reimplement anchor repair.

## Phase 4: Boundary and verification

- [ ] [parallel] r[virtualized_collections.boundary] Prove Ratcore virtualization contains no Flutter, Qt, Dioxus, DOM observer, Ratatui, native layout, text-measurement, scroll handle, async fetch, cache backend, filesystem, or executor types.
- [ ] [parallel] r[virtualized_collections.boundary.scenario] Run snapshot, measurement, materialization, correction, and identity-repair tests from plain bounded values.
- [ ] [serial] r[virtualized_collections.verification] Update viewport, invariant, accessibility, table/tree, fixture, replay, and parity evidence; run focused formatting, Ratcore, affected table/tree/showcase packages, metadata, hygiene/quality, dependency searches, and Cairn validation/gates while preserving the simple uniform path.
