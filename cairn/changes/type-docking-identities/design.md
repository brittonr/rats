## Context

Docking currently has overlapping models:

- Ratcore's shared tree uses `PanelId = String` and a validated rational `SplitRatio`.
- Ratcore's drag layer duplicates ratio semantics as `ResizeRatio` and carries raw panel, zone, tab, destination, and target strings.
- The window shell defines `ShellPanelId = String` separately from docking `PanelId`.
- Legacy `met-docking` uses string-keyed fixed zones, panel configurations, floating panels, drag/drop results, and presets.
- Flexible `met-docking` has `NodeId(pub String)` for zone/split/container nodes, but panels and legacy names are still raw strings and ratios are `f32`.

The accepted shared-docking specification already makes Ratcore the logical source of truth. This change narrows the remaining representation mismatch without moving persistence or renderer geometry into Ratcore.

## Decisions

### 1. Ratcore owns panel and docking-node identity

**Choice:** Add opaque `PanelId` and `DockNodeId` types in the shared docking domain. `PanelId` identifies panel content across layout, shell, drag, and adapters. `DockNodeId` identifies flexible zone, split, or container nodes. Operations still validate the node's required variant; a node ID does not falsely prove that a referenced node is a zone.

**Rationale:** Panel and tree-node identity are shared semantics. A separate `ZoneId` would require unsafe or validation-dependent conversion from IDs stored on an enum whose variant is known only after tree lookup.

### 2. Legacy names remain a separate migration namespace

**Choice:** Fixed-layout labels such as `left`, `center`, and `bottom_right` use `LegacyZoneName`, never `DockNodeId`. Migration maps are `LegacyZoneName -> DockNodeId`, panel collections use `PanelId`, and reverse mappings preserve both types.

**Rationale:** A human/configuration legacy name is not a generated tree-node identity even when the initial migrated node copies its text.

### 3. Re-export canonical identities instead of defining aliases to primitives

**Choice:** Window shell and renderer adapters re-export or directly use shared `PanelId`. They may expose compatibility type aliases to the newtype temporarily, but must not define independent aliases back to `String`. Target IDs that identify drag affordances rather than panels remain separate.

**Rationale:** An alias to a concrete newtype preserves type safety; an alias to the primitive does not.

### 4. Keep identity payloads private

**Choice:** Docking IDs provide explicit constructors/accessors, formatting, order/hash, and borrowed string lookup where required. No implicit `PanelId <-> DockNodeId` or `DockNodeId <-> LegacyZoneName` conversion exists. Generated node IDs retain a dedicated constructor; legacy conversion is named.

**Rationale:** Public tuple fields make representation and cross-domain reconstruction too easy.

### 5. Use one non-collapsing split ratio

**Choice:** Ratcore `SplitRatio` becomes the canonical ratio for layout splits and drag resize commits. Its representation remains private and enforces finite, strictly interior values. It supports exact numerator/denominator construction and checked conversion from legacy `f32`/`f64` values. `ResizeRatio` is removed or becomes a compatibility re-export to the same concrete type.

**Rationale:** Split and splitter-resize commits have the same invariant: neither child may collapse. A single type prevents divergent validation.

### 6. Keep persisted wire models explicit

**Choice:** Ratcore docking types remain pure and do not acquire storage ownership merely to support derives in `met-docking`. Meteorite uses versioned serializable DTOs or manual conversion that preserves current string identities and legacy ratio encoding. Conversion validates all IDs, duplicates, references, node kinds, ratios, and insertion bounds before replacing accepted layout state.

**Rationale:** Explicit DTOs align with the active persistence boundary and avoid coupling Ratcore's domain API to one storage schema.

### 7. Type public insertion positions

**Choice:** Public docking commands use a bounded `DockInsertionIndex` or equivalent opaque position type with checked conversions. Internal vector indexing remains `usize`; legacy `u32` payloads convert at the boundary. Out-of-range values follow existing append/clamp policy only when that policy is explicitly named by the operation.

**Rationale:** Repeated `usize`/`u32` casts currently scatter representation decisions and can hide truncation.

### 8. Migrate in compatibility slices

**Choice:** The migration order is:

1. introduce shared opaque identities and canonical ratio;
2. migrate Ratcore layout, shell, and drag contracts;
3. add Meteorite persisted DTO conversion tests;
4. migrate flexible layout operations and caches;
5. migrate legacy fixed zones, drag/drop, presets, and integration maps;
6. update Subwayrat/Meteorite adapters, examples, and evidence;
7. remove primitive compatibility paths.

**Rationale:** Shared types must exist before renderer models can converge, while storage conversion must be proven before changing persisted structures.

## Validation strategy

- Type-separation tests for panel, node, legacy-zone, drag-target, action, and insertion identities.
- Pure Ratcore tests for split/tab/focus/float/restore and drag resize using canonical identities and ratios.
- Checked ratio cases for zero, one, negative, overfull, NaN, infinities, denominator zero, and representative legacy values.
- DTO tests for current presets, round trips, duplicate panels/nodes, unknown references, unsupported versions, invalid ratios, and atomic fallback.
- Adapter parity tests comparing shared logical trees and diagnostics rather than DOM pixels or terminal cells.
- Static searches ensuring post-ingestion panel/node map keys and operation payloads are no longer raw strings.
- Focused `ratcore`, `met-docking`, applicable Subwayrat/showcase, formatting, metadata, quality/hygiene, and Cairn checks.

## Risks / Trade-offs

- Persisted layouts are compatibility-sensitive. No direct derive replacement lands without fixture-based round-trip evidence.
- Borrowed string map lookup is convenient but should not become an implicit cross-domain conversion.
- Rational and floating-point ratios may not round-trip bit-for-bit. Preserve legacy payloads in DTOs and compare projected geometry/policy, or version the representation explicitly.
- `DockNodeId` cannot prove node kind. Variant validation remains a reducer responsibility and must continue to fail closed.
- This change overlaps active persistence work at DTO seams; implementation order must be recorded rather than allowing either change to recreate primitive IDs.
