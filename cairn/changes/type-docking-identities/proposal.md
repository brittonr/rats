## Why

The accepted docking contract names stable panel IDs and shared layout semantics, but the implementations still cross several identity systems. Ratcore `PanelId` is a `String` alias, the window shell defines another panel alias, legacy Meteorite docking stores zones and panels in `HashMap<String, ...>`, flexible docking has a public-field `NodeId(String)` while panel IDs remain strings, and migration maps use strings for both legacy names and panel membership. APIs such as `move_panel(panel_id, target_zone_id, index)` therefore rely on parameter order and runtime lookup to distinguish domains.

Docking ratio handling is similarly split between Ratcore `SplitRatio`, drag `ResizeRatio`, and unchecked/clamped `f32` ratios in Meteorite. This creates duplicate validation, permits NaN or edge-collapse values in some paths, and complicates convergence on the shared core.

## What Changes

- Make Ratcore own an opaque canonical `PanelId` and docking-node identity used by shared layout operations and renderer adapters.
- Distinguish panel identity, flexible tree-node identity, and legacy fixed-zone names; do not use raw `String` as a map key or operation argument once input has crossed the migration boundary.
- Reuse canonical panel identity in the window/panel shell, drag commit operations, shared docking state, Meteorite legacy/flexible adapters, presets, and operation results.
- Consolidate split and resize ratio validation into one canonical non-collapsing ratio contract and convert legacy floating-point ratios only at explicit checked boundaries.
- Type insertion/tab positions where public `usize`/`u32` conversions currently leak across docking APIs.
- Preserve existing Meteorite layout and preset payloads through explicit versioned DTO conversion or documented migration rather than requiring Ratcore identity types to own storage I/O.
- Add compile-time identity separation, atomic migration, duplicate/stale reference, ratio boundary, and cross-renderer logical parity evidence.

## Out of Scope

- Pixel, percentage, distance, point, and rectangle unit wrappers, which are owned by `introduce-validated-value-types`.
- Rewriting renderer-owned drag hit-testing, DOM/Ratatui geometry, or visual previews.
- Replacing the docking tree shape, preset user experience, or panel content ownership.
- Assigning UUIDs to stable caller-owned panel names or changing serialized text without a versioned migration.
- Moving Serde, filesystem, browser storage, or preset I/O into Ratcore.
- General Ratcore action, focus, notification, workspace, document, or fixture identities, which are owned by `adopt-semantic-ratcore-identifiers`.

## Impact

- **Files**: `ratcore::docking`, docking drag and window shell contracts, `met-docking` legacy/flexible layout modules, presets/migration/integration, Subwayrat docking adapters and showcases, tests, and docking/invariant documentation.
- **API compatibility**: panel and node fields, map keys, commands, errors, and returns become typed; primitive constructors receive explicit ingestion helpers or migration notes.
- **Serialization**: Ratcore remains storage-agnostic. Meteorite persisted DTOs preserve existing panel/node strings and ratio encoding or bump schema versions with deterministic migration diagnostics.
- **Testing**: panel/node/legacy-name separation, checked ratio conversion, insertion index conversion, duplicate/stale IDs, preset round trips, unsupported/corrupt migration, equivalent shared operations, focused package checks, and Cairn gates.
