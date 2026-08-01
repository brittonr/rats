## Phase 1: Inventory and shared contracts

- [ ] [serial] r[typed_docking_identifiers.inventory] Inventory Ratcore and Meteorite panel, shell-panel, node, fixed-zone, legacy-name, drag-target, tab/destination, insertion-index, ratio, map-key, error, operation-result, and serialized fields; classify each namespace and wire contract.
- [ ] [serial] r[typed_docking_identifiers.identity_model] Define opaque `PanelId`, `DockNodeId`, and `LegacyZoneName` ownership, construction/access traits, generated versus legacy node creation, and forbidden cross-domain conversions.
- [ ] [parallel] r[typed_docking_identifiers.ratio] Specify canonical split-ratio representation, exact and legacy-float conversion, non-collapse policy, and compatibility treatment for `ResizeRatio`.
- [ ] [parallel] r[typed_docking_identifiers.persistence] Capture current layout/preset JSON fixtures, versions, ratio encodings, and fallback behavior before changing in-memory identity types.

## Phase 2: Ratcore migration

- [ ] [serial] r[typed_docking_identifiers.identity_model] Replace primitive Ratcore panel aliases and public docking-node representation with opaque canonical identities and migrate layout trees, constraints maps, focus, errors, operations, and projections.
- [ ] [serial] r[typed_docking_identifiers.shell_drag] Migrate window/panel shell and drag/resize operations to canonical panel/node identities while keeping affordance target and action identities distinct.
- [ ] [serial] r[typed_docking_identifiers.ratio] Consolidate `SplitRatio` and `ResizeRatio`, add checked legacy numeric conversion, and route split and resize commits through the same invariant.
- [ ] [parallel] r[typed_docking_identifiers.ratio.scenario] Add zero/edge/NaN/infinite/overflow and valid conversion tests plus equivalent split/resize projection tests.
- [ ] [serial] r[typed_docking_identifiers.insertion_index] Add a checked public insertion-position type and centralize `u32`/`usize` conversion and clamp/append policy.
- [ ] [parallel] r[typed_docking_identifiers.identity_model.scenario] Add compile-time identity separation and positive/negative split, tab, focus, float, restore, drag preview, commit, duplicate, stale, and wrong-node-kind tests.

## Phase 3: Meteorite and persistence migration

- [ ] [serial] r[typed_docking_identifiers.persistence] Add or update explicit Meteorite persisted DTOs and atomic conversions that preserve accepted ID text and current ratio encoding or perform a versioned migration with stable diagnostics.
- [ ] [parallel] r[typed_docking_identifiers.persistence.scenario] Test current fixture round trips, duplicate/unknown panel and node references, invalid ratios, unsupported versions, corrupt payloads, and safe fallback without partial mutation.
- [ ] [serial] r[typed_docking_identifiers.flexible_adapter] Migrate flexible layout content, operations, caches, builders, render metadata, floating panels, and integration maps to `PanelId`, `DockNodeId`, `LegacyZoneName`, and typed insertion positions.
- [ ] [serial] r[typed_docking_identifiers.legacy_adapter] Migrate legacy fixed zones, panel configurations, drag/drop results, presets, and legacy-state maps without conflating names, nodes, and panels.
- [ ] [parallel] r[typed_docking_identifiers.adapters.scenario] Add equivalent legacy/flexible/shared-core operation tests and renderer adapter parity for split, move, reorder, dock, float, focus, resize, and restore.

## Phase 4: Verification and cleanup

- [ ] [parallel] r[typed_docking_identifiers.boundary] Audit public and post-ingestion docking maps, command payloads, results, and errors for remaining raw panel/node/legacy-name strings and duplicate ratio types; document any raw DTO exception.
- [ ] [serial] r[typed_docking_identifiers.compatibility] Publish source and serialized migration guidance, deprecate temporary primitive helpers, and coordinate durable DTO ownership with the active application-persistence change.
- [ ] [serial] r[typed_docking_identifiers.verification] Update docking, invariant, shell, drag, persistence, and parity evidence; run focused formatting, `ratcore`, `met-docking`, applicable Subwayrat/showcase, metadata, hygiene/quality, and Cairn checks without accepting silent preset drift.
