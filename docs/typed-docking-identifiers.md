# Typed docking identifiers

## Scope

The docking domain now uses one Ratcore-owned vocabulary:

- `PanelId` identifies caller-owned panel content.
- `DockNodeId` identifies flexible layout nodes.
- `LegacyZoneName` identifies fixed-layout names only at migration boundaries.
- `DockInsertionIndex` represents tab insertion and reorder positions.
- `SplitRatio` is the sole non-collapsing split/resize ratio.

These types are pure logic. Ratcore does not depend on Serde, UUID generation, Dioxus, Ratatui, browser APIs, clocks, executors, filesystems, processes, or networks. Meteorite owns UUID generation, persistence DTOs, migration, and geometry projection.

## Migration inventory

| Previous representation | Canonical representation | Boundary |
| --- | --- | --- |
| Ratcore `PanelId = String` and `ShellPanelId = String` | Ratcore `PanelId`; shell compatibility name aliases that canonical type | Application construction uses `PanelId::new`. |
| Meteorite flexible `NodeId(pub String)` | Ratcore `DockNodeId`; `NodeId` remains only a source-compatible name for that type | `generated_node_id` is the renderer-owned UUID shell. |
| Fixed zone names mixed with flexible node IDs | `LegacyZoneName` and `DockNodeId` | `DockNodeId::from_legacy_name` is the named conversion path and preserves v1 text. |
| Panel IDs in layout trees, maps, shell state, drag operations, results, and diagnostics as strings | `PanelId` | Explicit v1 DTOs retain strings only on the wire. |
| `usize`/`u32` insertion and reorder fields | `DockInsertionIndex` | `checked_for_len` rejects a position for a collection; `clamped_for_len` applies explicit append/clamp policy. |
| Ratcore `SplitRatio` plus drag `ResizeRatio` and Meteorite `f32` ratios | Ratcore `SplitRatio`; `ResizeRatio` is a compatibility name for the same type | `try_from_legacy_f32/f64` validates old payloads; renderers call `as_legacy_f32` only for local geometry. |

The migrated fields include Ratcore arrangement state/tree/errors, shell selection, drag dock operations and target diagnostics, Meteorite fixed layout maps/zones/panels/drop results, flexible tree nodes/caches/operations/results, legacy adapters, migration helpers, and preset builders. As part of the migration, the former 844-line drag module was split into geometry, model, reducer, and test files, and the former 752-line shell module was split into model, projection, behavior, and test files. The public `ratcore::docking` imports remain stable.

## Identity behavior

Identifier wrappers expose stable text, ordering, hashing, map-key behavior, and explicit construction without implicit conversion between namespaces. Compile-fail documentation proves that a `PanelId` cannot be assigned to `DockNodeId`, and that `LegacyZoneName` cannot be assigned to `DockNodeId`. A legacy fixed name crosses into the flexible namespace only through `DockNodeId::from_legacy_name`.

Generated node identity remains outside Ratcore. Meteorite's `generated_node_id` obtains a UUID and passes the resulting explicit text into `DockNodeId::generated`.

`PanelId::new` wraps caller-supplied text without validating it. Ratcore layout operations reject an empty new panel ID with `DockingError::UnknownPanel`, and `DockLayout::validate`/`restore` reject empty IDs in leaves, tabs, and floating panels. `DockLayout::new` is infallible, so callers constructing a root from untrusted text must validate it before using the layout. Meteorite's legacy shared-core adapter rejects an empty root or tab ID before building the layout and returns its safe fallback with a `MissingPanel` diagnostic.

## Insertion policy

`DockInsertionIndex` hides its host representation and supports checked `u32`, `u64`, and `u128` conversion. A value larger than `usize::MAX` fails with `DockingError::InvalidInsertionIndex`; there is no truncating cast. Collection operations choose policy explicitly:

- `checked_for_len(len)` returns `None` outside `0..=len`;
- `clamped_for_len(len)` maps an oversized request to append position `len`;
- fixed and flexible tab insertion and reorder paths receive `DockInsertionIndex`, not public `usize` or `u32`.

## Ratio policy

`SplitRatio::new(numerator, denominator)` accepts only `0 < numerator < denominator`, reduces exact fractions, and cannot represent a collapsed pane. Legacy conversion rejects NaN, positive or negative infinity, negative values, zero, one, and overfull values. `complement` preserves the non-collapsing invariant. Ratcore computes integer projection without unchecked division.

Meteorite stores `SplitRatio` in flexible tree nodes, split/resize operations, operation results, and presets. Renderer-local geometry and v1 DTO serialization both use `as_legacy_f32`; neither stores a second domain ratio. Reduced numerator and denominator components that fit `u16` project without decimal formatting or heap allocation; larger components keep the existing decimal conversion. Canonical fractions finer than the legacy millionth grid clamp to its nearest non-collapsing endpoint when projected, so even extreme splits remain deserializable, although v1 cannot retain their exact fraction. Representative `7/20` conversion remains `0.35`, and Ratcore projection tests preserve expected dimensions.

## Version-one persistence

Persistence compatibility is explicit rather than derived on canonical domain identities:

- `meteorite/crates/met-docking/src/flexible_layout/wire.rs` defines `LayoutTreeV1Dto` and the recursive v1 node/content DTOs.
- `meteorite/crates/met-docking/src/wire_v1.rs` converts fixed-layout map keys, panel vectors, active panels, floating panels, and panel configurations.
- Existing JSON still uses string IDs, floating ratios, externally tagged node variants, and the existing preset/layout field names.

Deserialization rejects empty IDs, duplicate node IDs, duplicate panel IDs, cross-zone duplicate panel IDs, missing active panels, mismatched map-key/value identities, invalid ratios, out-of-range container selection, and trees at or beyond the recursion limit. Conversion completes before a `LayoutTree` rebuild, so malformed persisted state returns a Serde diagnostic rather than entering canonical state or reaching the tree's depth assertion.

Checked compatibility tests cover an unchanged v1 single-zone tree payload, an unchanged empty fixed-layout payload, current preset round trips, malformed IDs, invalid active-panel relations, and invalid legacy ratios.

## Ownership boundary

Ratcore owns semantic identity, validated ratio arithmetic, insertion-position representation, arrangement transitions, shell messages, and renderer-neutral drag intents. Meteorite owns fixed-layout names, UUID generation, Serde DTOs, preset storage, browser drag geometry, rectangle arithmetic, and migration from fixed layouts. Caller-owned panel content and renderer markup remain outside Ratcore.

Raw strings and floats are allowed only in named ingestion/projection boundaries:

- `LayoutTreeV1Dto` and `wire_v1` persistence conversion;
- `SharedDockSnapshotV1` compatibility payloads;
- legacy builder inputs that immediately validate/convert;
- renderer-local rectangle projection.

`cargo xtask check docking-identities` rejects string aliases, tuple-string node IDs, raw semantic public fields, raw insertion positions, duplicate ratio structs, Ratcore framework/persistence/generation dependencies, and stale checked evidence.

## Evidence and validation

The stable receipt is checked at `docs/generated/docking/typed-identities.txt`. It records independent identity namespaces, named legacy migration, exact/legacy ratio projection, checked/clamped insertion behavior, and unchanged v1 JSON shapes.

Run:

```bash
./tools/check-workspace.sh docking-identities
```

The profile format-checks `ratcore` and `met-docking`, runs focused Ratcore docking tests, runs the full `met-docking` suite, enforces static boundaries, regenerates the receipt, and compares it byte-for-byte. The profile is included in maintained `all`.

Strict no-dependency `met-docking` Clippy passes. Strict Ratcore library Clippy remains blocked by 162 pre-existing errors and reports no `ratcore/src/arrange` or `ratcore/src/docking` path. The official Octet gate remains fail-closed on 1,568 currently observed unbaselined workspace IDs (coverage varies with target-cache warmth) and reports zero finding in the Ratcore docking/arrangement and Meteorite docking slice. No lint, baseline, stable ID, or maintained-scope requirement is weakened by this change.
